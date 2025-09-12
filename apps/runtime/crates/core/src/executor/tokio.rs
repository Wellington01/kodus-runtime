use super::{Runtime, RuntimeConfig, HealthStatus, ShutdownError};
use std::sync::Arc;
use tokio::sync::{Semaphore, RwLock};
use std::future::Future;

pub struct TokioRuntime {
    config: RuntimeConfig,
    semaphore: Arc<Semaphore>,
    stats: Arc<RwLock<RuntimeStats>>,
}

#[derive(Debug, Default)]
struct RuntimeStats {
    total_tasks_processed: u64,
    error_count: u64,
    active_tasks: usize,
}

impl TokioRuntime {
    pub fn new() -> Result<Self, std::io::Error> {
        Ok(Self {
            config: RuntimeConfig::default(),
            semaphore: Arc::new(Semaphore::new(1000)),
            stats: Arc::new(RwLock::new(RuntimeStats::default())),
        })
    }

    pub fn with_config(mut self, config: RuntimeConfig) -> Self {
        self.config = config.clone();
        self.semaphore = Arc::new(Semaphore::new(config.max_concurrent_tasks));
        self
    }
}

impl Runtime for TokioRuntime {
    fn spawn<Fut>(&self, fut: Fut) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send>>
    where
        Fut: Future<Output = ()> + Send + 'static,
    {
        let semaphore = self.semaphore.clone();
        let stats = self.stats.clone();

        Box::pin(async move {
            let _permit = semaphore.acquire().await.unwrap();
            
            // Incrementar contador de tarefas ativas
            {
                let mut stats = stats.write().await;
                stats.active_tasks += 1;
            }

            fut.await;

            // Decrementar contador de tarefas ativas
            {
                let mut stats = stats.write().await;
                stats.active_tasks = stats.active_tasks.saturating_sub(1);
                stats.total_tasks_processed += 1;
            }
        })
    }

    fn spawn_with_priority<Fut>(&self, _priority: u8, fut: Fut) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send>>
    where
        Fut: Future<Output = ()> + Send + 'static,
    {
        // Tokio não tem prioridade nativa, mas podemos implementar com spawn_blocking
        // Por enquanto, usa spawn normal
        self.spawn(fut)
    }

    async fn shutdown(&self) -> Result<(), ShutdownError> {
        // Implementar graceful shutdown
        // Por enquanto, apenas retorna Ok
        Ok(())
    }

    async fn health_check(&self) -> HealthStatus {
        // Em uma implementação real, isso seria async
        // Por enquanto, retorna status básico
        let stats = self.stats.read().await;
        HealthStatus {
            is_healthy: true,
            active_tasks: stats.active_tasks,
            total_tasks_processed: stats.total_tasks_processed,
            error_count: stats.error_count,
        }
    }

    fn config(&self) -> &RuntimeConfig {
        &self.config
    }
}

impl Default for TokioRuntime {
    fn default() -> Self {
        Self::new().expect("Failed to create TokioRuntime")
    }
}
