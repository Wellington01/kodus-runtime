use kodus_core::executor::{Runtime, tokio::TokioRuntime, RuntimeConfig};
use std::time::Duration;

#[tokio::test]
async fn tokio_runtime_counts_tasks() {
    let runtime = TokioRuntime::new().unwrap().with_config(RuntimeConfig {
        max_concurrent_tasks: 8,
        shutdown_timeout: Duration::from_secs(1),
        health_check_interval: Duration::from_millis(10),
    });

    let mut tasks = Vec::new();
    for _ in 0..10u8 {
        let fut = runtime.spawn(async move {
            // simulate small work
        });
        tasks.push(fut);
    }

    for fut in tasks {
        fut.await;
    }

    let health = runtime.health_check().await;
    assert!(health.is_healthy);
    assert_eq!(health.active_tasks, 0);
    assert_eq!(health.total_tasks_processed, 10);
}


