use kodus_core::{
    config::Config,
    executor::{Runtime, tokio::TokioRuntime},
    queue::{Event, Priority},
    store::DurableStore,
};
use uuid::Uuid;
use std::time::Duration;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 1. Carregar configuração
    let config = Config::default();
    config.validate().map_err(|e| anyhow::anyhow!("Config validation failed: {:?}", e))?;
    println!("✅ Configuração carregada e validada");

    // 2. Inicializar runtime com configuração
    let runtime_config = kodus_core::executor::RuntimeConfig {
        max_concurrent_tasks: config.runtime.max_concurrent_tasks,
        shutdown_timeout: Duration::from_secs(config.runtime.shutdown_timeout_secs),
        health_check_interval: Duration::from_secs(config.runtime.health_check_interval_secs),
    };
    let runtime = TokioRuntime::new()?
        .with_config(runtime_config);
    println!("✅ Runtime inicializado");

    #[cfg(feature = "otel")]
    {
        use kodus_core::telemetry;
        if let Err(e) = telemetry::init(&config.telemetry) {
            eprintln!("⚠️  Falha ao iniciar telemetria: {}", e);
        } else {
            println!("✅ Telemetria inicializada");
        }
    }

    // 3. Garantir que o diretório de dados existe
    config.ensure_data_dir()?;
    
    // 4. Inicializar store
    let data_dir = config.get_data_dir()?.to_string_lossy().to_string();
    let store = DurableStore::open(&data_dir)?
        .with_batch_size(config.store.batch_size)
        .with_compression(config.store.compression_enabled);
    println!("✅ Store inicializado em: {}", data_dir);

    // 4. Criar eventos com metadata rica
    let correlation_id = Uuid::new_v4();
    let mut events = Vec::new();

    // Evento de alta prioridade
    let high_priority_event = Event::new(
        b"critical data".to_vec(),
        "payment-service".to_string(),
    )
    .with_priority(Priority::High)
    .with_correlation_id(correlation_id)
    .with_user_id("user-123".to_string())
    .with_tag("environment".to_string(), "production".to_string())
    .with_tag("region".to_string(), "us-east-1".to_string());

    // Evento normal
    let normal_event = Event::new(
        b"regular data".to_vec(),
        "user-service".to_string(),
    )
    .with_priority(Priority::Normal)
    .with_correlation_id(correlation_id)
    .with_user_id("user-456".to_string());

    events.push(high_priority_event);
    events.push(normal_event);

    // 5. Processar eventos em batch
    println!("📦 Processando {} eventos em batch...", events.len());
    let ids = store.persist_batch(events).await?;
    println!("✅ {} eventos persistidos com IDs: {:?}", ids.len(), ids);

    // 6. Demonstrar busca por metadata
    println!("🔍 Buscando eventos por correlation_id...");
    let correlated_events = store.find_by_correlation_id(correlation_id)?;
    println!("✅ Encontrados {} eventos correlacionados", correlated_events.len());

    for (id, event) in correlated_events {
        println!("  - ID: {}, Source: {}, Priority: {:?}", 
                 id, event.metadata.source, event.priority);
    }

    // 7. Demonstrar busca por source
    println!("🔍 Buscando eventos do payment-service...");
    let payment_events = store.find_by_source("payment-service")?;
    println!("✅ Encontrados {} eventos do payment-service", payment_events.len());

    // 8. Demonstrar estatísticas
    let stats = store.stats()?;
    println!("📊 Estatísticas do store:");
    println!("  - Total de eventos: {}", stats.total_events);
    println!("  - Tree stats: {:?}", stats.tree_stats);

    // 9. Demonstrar health check do runtime
    let health = runtime.health_check().await;
    println!("🏥 Health check do runtime:");
    println!("  - Healthy: {}", health.is_healthy);
    println!("  - Active tasks: {}", health.active_tasks);
    println!("  - Total processed: {}", health.total_tasks_processed);
    println!("  - Error count: {}", health.error_count);

    // 10. Demonstrar configuração do runtime
    let runtime_config = runtime.config();
    println!("⚙️ Configuração do runtime:");
    println!("  - Max concurrent tasks: {}", runtime_config.max_concurrent_tasks);
    println!("  - Shutdown timeout: {:?}", runtime_config.shutdown_timeout);
    println!("  - Health check interval: {:?}", runtime_config.health_check_interval);

    println!("🎉 Demonstração concluída com sucesso!");
    Ok(())
} 