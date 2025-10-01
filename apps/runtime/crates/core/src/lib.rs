#![deny(unsafe_code)]
pub mod config;
pub mod executor;
pub mod queue;
pub mod store;
pub mod workflow;
#[cfg(feature = "otel")]
pub mod telemetry;

// Re-exports para facilitar uso
pub use queue::{Event, Priority, EventMetadata, RetryPolicy};
pub use store::{DurableStore, StoreError};
pub use workflow::{WorkflowBuilder, WorkflowEngine, WorkflowDefinition};
