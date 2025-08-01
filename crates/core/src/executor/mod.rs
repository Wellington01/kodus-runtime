use std::future::Future;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct RuntimeConfig {
    pub max_concurrent_tasks: usize,
    pub shutdown_timeout: Duration,
    pub health_check_interval: Duration,
}

impl Default for RuntimeConfig {
    fn default() -> Self {
        Self {
            max_concurrent_tasks: 1000,
            shutdown_timeout: Duration::from_secs(30),
            health_check_interval: Duration::from_secs(5),
        }
    }
}

#[derive(Debug)]
pub struct HealthStatus {
    pub is_healthy: bool,
    pub active_tasks: usize,
    pub total_tasks_processed: u64,
    pub error_count: u64,
}

#[allow(async_fn_in_trait)]
pub trait Runtime: Send + Sync {
    fn spawn<Fut>(&self, fut: Fut) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send>>
    where
        Fut: Future<Output = ()> + Send + 'static;

    fn spawn_with_priority<Fut>(&self, priority: u8, fut: Fut) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send>>
    where
        Fut: Future<Output = ()> + Send + 'static;

    async fn shutdown(&self) -> Result<(), ShutdownError>;

    async fn health_check(&self) -> HealthStatus;

    fn config(&self) -> &RuntimeConfig;
}

#[derive(Debug, thiserror::Error)]
pub enum ShutdownError {
    #[error("Shutdown timeout")]
    Timeout,
    #[error("Runtime error: {0}")]
    Runtime(String),
}

#[cfg(feature = "async-runtime")]
pub mod tokio;

#[cfg(feature = "fiber")]
pub mod fiber;
