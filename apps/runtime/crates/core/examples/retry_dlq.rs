use kodus_core::{
    config::Config,
    queue::{Event, Priority, RetryPolicy, DeadLetterEvent, new_dead_letter_queue},
    store::DurableStore,
};
use uuid::Uuid;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 1. Configuração
    let config = Config::default();
    config.ensure_data_dir()?;
    
    let data_dir = config.get_data_dir()?.to_string_lossy().to_string();
    let store = DurableStore::open(&data_dir)?;
    println!("✅ Store inicializado em: {}", data_dir);

    // 2. Criar dead letter queue
    let (dlq_sender, mut dlq_receiver) = new_dead_letter_queue(100);
    let dlq_sender = std::sync::Arc::new(dlq_sender);

    // 3. Configurar retry policy
    let retry_policy = RetryPolicy {
        max_retries: 3,
        initial_delay_ms: 1000,
        max_delay_ms: 10000,
        backoff_multiplier: 2.0,
    };

    println!("🔄 Configurando retry policy: {:?}", retry_policy);

    // 4. Criar eventos de teste com diferentes cenários
    let events = vec![
        // Evento que vai falhar algumas vezes mas depois suceder
        Event::new(
            b"event_that_will_succeed".to_vec(),
            "retry-test".to_string(),
        )
        .with_priority(Priority::High)
        .with_correlation_id(Uuid::new_v4())
        .with_tag("should_succeed_after_retries".to_string(), "true".to_string()),

        // Evento que vai falhar sempre e ir para DLQ
        Event::new(
            b"event_that_will_fail".to_vec(),
            "retry-test".to_string(),
        )
        .with_priority(Priority::Normal)
        .with_correlation_id(Uuid::new_v4())
        .with_tag("will_fail_always".to_string(), "true".to_string()),

        // Evento que vai suceder imediatamente
        Event::new(
            b"event_that_succeeds_immediately".to_vec(),
            "retry-test".to_string(),
        )
        .with_priority(Priority::Low)
        .with_correlation_id(Uuid::new_v4())
        .with_tag("succeeds_immediately".to_string(), "true".to_string()),
    ];

    // 5. Processar eventos com retry logic
    println!("🔄 Processando {} eventos com retry logic...", events.len());

    for (i, mut event) in events.into_iter().enumerate() {
        println!("\n--- Processando Evento {} ---", i + 1);
        println!("Evento: {:?}", event.metadata);

        let mut success = false;
        let mut attempts = 0;

        while !success && event.should_retry(retry_policy.max_retries) {
            attempts += 1;
            println!("  Tentativa {} de {}", attempts, retry_policy.max_retries + 1);

            // Simular processamento que pode falhar
            match simulate_processing(&event).await {
                Ok(_) => {
                    println!("  ✅ Sucesso na tentativa {}!", attempts);
                    success = true;
                    
                    // Persistir evento processado
                    let id = store.persist_event(&event).await?;
                    println!("  💾 Evento persistido com ID: {}", id);
                }
                Err(e) => {
                    println!("  ❌ Falha na tentativa {}: {}", attempts, e);
                    
                    if event.is_dead_letter(retry_policy.max_retries) {
                        println!("  📮 Evento excedeu max_retries, enviando para DLQ");
                        
                        let dlq_event = DeadLetterEvent::new(
                            event.clone(),
                            format!("Falhou após {} tentativas: {}", attempts, e),
                        );
                        
                        if let Err(e) = dlq_sender.send(dlq_event).await {
                            println!("  ⚠️ Erro ao enviar para DLQ: {}", e);
                        }
                        break;
                    } else {
                        // Incrementar retry count e calcular delay
                        event.increment_retry();
                        let delay = retry_policy.calculate_delay(event.retry_count);
                        println!("  ⏳ Aguardando {}ms antes da próxima tentativa...", delay);
                        tokio::time::sleep(tokio::time::Duration::from_millis(delay)).await;
                    }
                }
            }
        }

        if !success {
            println!("  📋 Evento finalizado sem sucesso após {} tentativas", attempts);
        }
    }

    // 6. Processar dead letter queue
    println!("\n📮 Processando Dead Letter Queue...");
    let mut dlq_count = 0;
    
    while let Ok(dlq_event) = dlq_receiver.try_recv() {
        dlq_count += 1;
        println!("  📋 DLQ Event {}:", dlq_count);
        println!("    - Original ID: {}", dlq_event.original_event.id);
        println!("    - Failure Reason: {}", dlq_event.failure_reason);
        println!("    - Failed At: {}", dlq_event.failed_at);
        println!("    - Total Retries: {}", dlq_event.total_retries);
        
        // Persistir evento da DLQ
        let id = store.persist_event(&dlq_event.original_event).await?;
        println!("    - Persistido com ID: {}", id);
    }

    if dlq_count == 0 {
        println!("  ✅ Nenhum evento na DLQ");
    }

    // 7. Estatísticas finais
    let stats = store.stats()?;
    println!("\n📊 Estatísticas finais:");
    println!("  - Total de eventos no store: {}", stats.total_events);
    println!("  - Eventos na DLQ: {}", dlq_count);

    // 8. Buscar eventos por source
    println!("\n🔍 Buscando eventos por source...");
    let retry_events = store.find_by_source("retry-test")?;
    println!("  - Encontrados {} eventos do retry-test", retry_events.len());

    for (id, event) in retry_events {
        println!("  - ID: {}, Retry Count: {}, Tags: {:?}", 
                 id, event.retry_count, event.metadata.tags);
    }

    println!("\n🎉 Demonstração do retry e DLQ concluída!");
    Ok(())
}

// Função que simula processamento que pode falhar
async fn simulate_processing(event: &Event) -> Result<(), String> {
    // Simular diferentes cenários baseados nas tags do evento
    if let Some(tag_value) = event.metadata.tags.get("will_fail_always") {
        if tag_value == "true" {
            return Err("Processamento sempre falha".to_string());
        }
    }

    if let Some(tag_value) = event.metadata.tags.get("should_succeed_after_retries") {
        if tag_value == "true" {
            // Só sucede após algumas tentativas
            if event.retry_count < 2 {
                return Err(format!("Processamento falha na tentativa {}", event.retry_count + 1));
            }
        }
    }

    if let Some(tag_value) = event.metadata.tags.get("succeeds_immediately") {
        if tag_value == "true" {
            // Sucede imediatamente
            return Ok(());
        }
    }

    // Comportamento padrão: sucesso
    Ok(())
} 