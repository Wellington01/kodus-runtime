use super::{HealthStatus, Runtime, RuntimeConfig, ShutdownError};
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, atomic::{AtomicU64, AtomicUsize, Ordering}};

#[derive(Debug, Default)]
struct FiberStats {
    total_tasks_processed: AtomicU64,
    error_count: AtomicU64,
    active_tasks: AtomicUsize,
}

pub struct FiberRuntime {
    config: RuntimeConfig,
    stats: Arc<FiberStats>,
}

impl FiberRuntime {
    pub fn new() -> Result<Self, std::io::Error> {
        Ok(Self {
            config: RuntimeConfig::default(),
            stats: Arc::new(FiberStats::default()),
        })
    }

    pub fn with_config(mut self, config: RuntimeConfig) -> Self {
        self.config = config;
        self
    }
}

impl Runtime for FiberRuntime {
    fn spawn<Fut>(&self, fut: Fut) -> Pin<Box<dyn Future<Output = ()> + Send>>
    where
        Fut: Future<Output = ()> + Send + 'static,
    {
        let stats = self.stats.clone();
        Box::pin(async move {
            stats.active_tasks.fetch_add(1, Ordering::SeqCst);
            // Executa o futuro diretamente neste executor simplificado
            fut.await;
            stats.active_tasks.fetch_sub(1, Ordering::SeqCst);
            stats.total_tasks_processed.fetch_add(1, Ordering::SeqCst);
        })
    }

    fn spawn_with_priority<Fut>(&self, _priority: u8, fut: Fut) -> Pin<Box<dyn Future<Output = ()> + Send>>
    where
        Fut: Future<Output = ()> + Send + 'static,
    {
        self.spawn(fut)
    }

    async fn shutdown(&self) -> Result<(), ShutdownError> {
        Ok(())
    }

    async fn health_check(&self) -> HealthStatus {
        HealthStatus {
            is_healthy: true,
            active_tasks: self.stats.active_tasks.load(Ordering::SeqCst),
            total_tasks_processed: self.stats.total_tasks_processed.load(Ordering::SeqCst),
            error_count: self.stats.error_count.load(Ordering::SeqCst),
        }
    }

    fn config(&self) -> &RuntimeConfig {
        &self.config
    }
}
