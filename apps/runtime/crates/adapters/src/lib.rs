//! Adapters crate for external service integrations

pub mod kafka;
pub mod nats;
pub mod openai;

// Re-exports for convenience
pub use openai::{OpenAIAdapter, OpenAIMessage, OpenAIRequest, OpenAIResponse, OpenAIError};
