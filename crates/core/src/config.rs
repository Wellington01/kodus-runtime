use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Config {
    pub runtime: RuntimeConfig,
    pub store: StoreConfig,
    pub queue: QueueConfig,
    pub telemetry: TelemetryConfig,
    pub adapters: HashMap<String, AdapterConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeConfig {
    pub executor_type: ExecutorType,
    pub max_concurrent_tasks: usize,
    pub shutdown_timeout_secs: u64,
    pub health_check_interval_secs: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ExecutorType {
    Tokio,
    Fiber,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoreConfig {
    pub data_dir: String,
    pub batch_size: usize,
    pub compression_enabled: bool,
    pub cache_enabled: bool,
    pub max_cache_size: usize,
    pub cleanup_old_snapshots: bool,
    pub max_snapshots_to_keep: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueueConfig {
    pub capacity: usize,
    pub priority_enabled: bool,
    pub dead_letter_queue_enabled: bool,
    pub retry_policy: RetryPolicy,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetryPolicy {
    pub max_retries: u32,
    pub initial_delay_ms: u64,
    pub max_delay_ms: u64,
    pub backoff_multiplier: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetryConfig {
    pub enabled: bool,
    pub endpoint: String,
    pub service_name: String,
    pub service_version: String,
    pub metrics_enabled: bool,
    pub tracing_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdapterConfig {
    pub adapter_type: String,
    pub connection_string: String,
    pub credentials: Option<Credentials>,
    pub options: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Credentials {
    pub username: String,
    pub password: String,
}



impl Default for RuntimeConfig {
    fn default() -> Self {
        Self {
            executor_type: ExecutorType::Tokio,
            max_concurrent_tasks: 1000,
            shutdown_timeout_secs: 30,
            health_check_interval_secs: 5,
        }
    }
}

impl Default for StoreConfig {
    fn default() -> Self {
        Self {
            data_dir: "data".to_string(),
            batch_size: 1000,
            compression_enabled: false,
            cache_enabled: true,
            max_cache_size: 10000,
            cleanup_old_snapshots: true,
            max_snapshots_to_keep: 10,
        }
    }
}

impl Default for QueueConfig {
    fn default() -> Self {
        Self {
            capacity: 10000,
            priority_enabled: true,
            dead_letter_queue_enabled: true,
            retry_policy: RetryPolicy::default(),
        }
    }
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_retries: 3,
            initial_delay_ms: 1000,
            max_delay_ms: 30000,
            backoff_multiplier: 2.0,
        }
    }
}

impl Default for TelemetryConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            endpoint: "http://localhost:4318".to_string(),
            service_name: "kodus-runtime".to_string(),
            service_version: env!("CARGO_PKG_VERSION").to_string(),
            metrics_enabled: true,
            tracing_enabled: true,
        }
    }
}

impl Config {
    pub fn from_file(path: &str) -> anyhow::Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let config: Config = serde_json::from_str(&content)?;
        Ok(config)
    }

    pub fn to_file(&self, path: &str) -> anyhow::Result<()> {
        let content = serde_json::to_string_pretty(self)?;
        std::fs::write(path, content)?;
        Ok(())
    }

    pub fn validate(&self) -> Result<(), Vec<String>> {
        let mut errors = Vec::new();

        if self.runtime.max_concurrent_tasks == 0 {
            errors.push("max_concurrent_tasks must be greater than 0".to_string());
        }

        if self.queue.capacity == 0 {
            errors.push("queue capacity must be greater than 0".to_string());
        }

        if self.store.batch_size == 0 {
            errors.push("store batch_size must be greater than 0".to_string());
        }

        // Validar data_dir
        if self.store.data_dir.is_empty() {
            errors.push("data_dir cannot be empty".to_string());
        }

        // Validar que data_dir não é um caminho relativo perigoso
        let data_path = PathBuf::from(&self.store.data_dir);
        if data_path.is_absolute() {
            match std::env::current_dir() {
                Ok(current_dir) => {
                    if !data_path.starts_with(current_dir) {
                        errors.push("data_dir must be relative to current directory or a safe absolute path".to_string());
                    }
                }
                Err(_) => {
                    errors.push("could not determine current directory".to_string());
                }
            }
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }

    /// Retorna o caminho absoluto para o diretório de dados
    pub fn get_data_dir(&self) -> anyhow::Result<PathBuf> {
        let data_path = PathBuf::from(&self.store.data_dir);
        
        if data_path.is_absolute() {
            Ok(data_path)
        } else {
            let current_dir = std::env::current_dir()?;
            Ok(current_dir.join(data_path))
        }
    }

    /// Cria o diretório de dados se não existir
    pub fn ensure_data_dir(&self) -> anyhow::Result<()> {
        let data_dir = self.get_data_dir()?;
        std::fs::create_dir_all(&data_dir)?;
        Ok(())
    }
} 