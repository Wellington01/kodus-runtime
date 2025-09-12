use kodus_core::{
    config::Config,
    queue::{Event, Priority, RetryPolicy},
    store::DurableStore,
    workflow::{WorkflowBuilder, WorkflowEngine, ErrorHandling},
};
use std::collections::HashMap;
use uuid::Uuid;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 1. Configuração
    let config = Config::default();
    config.ensure_data_dir()?;
    
    let data_dir = config.get_data_dir()?.to_string_lossy().to_string();
    let store = DurableStore::open(&data_dir)?;
    println!("✅ Store inicializado em: {}", data_dir);

    // 2. Criar workflow engine
    let mut workflow_engine = WorkflowEngine::new(store);

    // 3. Criar workflow usando builder
    let workflow = WorkflowBuilder::new("payment-processing".to_string())
        .with_description("Process payment events with validation and transformation".to_string())
        .add_filter_step("validate-user".to_string(), "user_id".to_string())
        .add_transform_step("enrich-payment".to_string(), {
            let mut config = HashMap::new();
            config.insert("enrich_type".to_string(), serde_json::Value::String("payment".to_string()));
            config
        })
        .add_delay_step("processing-delay".to_string(), 1000) // 1 segundo
        .with_error_handling(ErrorHandling {
            max_retries: 3,
            dead_letter_queue: true,
            error_step: None,
        })
        .with_retry_policy(RetryPolicy {
            max_retries: 2,
            initial_delay_ms: 500,
            max_delay_ms: 5000,
            backoff_multiplier: 1.5,
        })
        .build();

    // 4. Registrar workflow
    workflow_engine.register_workflow(workflow.clone());
    println!("✅ Workflow registrado: {}", workflow.name);

    // 5. Criar eventos de teste
    let events = vec![
        // Evento válido
        Event::new(
            b"payment_data_1".to_vec(),
            "payment-service".to_string(),
        )
        .with_priority(Priority::High)
        .with_user_id("user-123".to_string())
        .with_correlation_id(Uuid::new_v4())
        .with_tag("user_id".to_string(), "user-123".to_string())
        .with_tag("payment_amount".to_string(), "100.00".to_string()),

        // Evento inválido (sem user_id)
        Event::new(
            b"payment_data_2".to_vec(),
            "payment-service".to_string(),
        )
        .with_priority(Priority::Normal)
        .with_correlation_id(Uuid::new_v4())
        .with_tag("payment_amount".to_string(), "50.00".to_string()),
    ];

    // 6. Processar eventos através do workflow
    println!("🔄 Processando {} eventos através do workflow...", events.len());

    for (i, event) in events.into_iter().enumerate() {
        println!("\n--- Processando Evento {} ---", i + 1);
        println!("Evento original: {:?}", event.metadata);

        match workflow_engine.execute_workflow(workflow.id, event).await {
            Ok(processed_event) => {
                println!("✅ Evento processado com sucesso!");
                println!("Tags após processamento: {:?}", processed_event.metadata.tags);
                
                // Persistir evento processado
                let id = workflow_engine.store.persist_event(&processed_event).await?;
                println!("💾 Evento persistido com ID: {}", id);
            }
            Err(e) => {
                println!("❌ Erro ao processar evento: {}", e);
                
                // Simular dead letter queue
                println!("📮 Evento enviado para dead letter queue");
            }
        }
    }

    // 7. Demonstrar estatísticas
    let stats = workflow_engine.store.stats()?;
    println!("\n📊 Estatísticas finais:");
    println!("  - Total de eventos no store: {}", stats.total_events);

    // 8. Buscar eventos processados
    println!("\n🔍 Buscando eventos processados...");
    let processed_events = workflow_engine.store.find_by_source("payment-service")?;
    println!("  - Encontrados {} eventos do payment-service", processed_events.len());

    for (id, event) in processed_events {
        println!("  - ID: {}, Tags: {:?}", id, event.metadata.tags);
    }

    println!("\n🎉 Demonstração do workflow concluída!");
    Ok(())
} 