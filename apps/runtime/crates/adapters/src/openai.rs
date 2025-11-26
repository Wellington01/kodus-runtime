use kodus_core::{Event, Priority};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tracing::{info, warn, error, instrument};

/// OpenAI API client adapter for Kodus Runtime
#[derive(Clone)]
pub struct OpenAIAdapter {
    client: Client,
    api_key: Arc<String>,
    base_url: Arc<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIRequest {
    pub model: String,
    pub messages: Vec<OpenAIMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIChoice {
    pub index: u32,
    pub message: OpenAIMessage,
    pub finish_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIUsage {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub total_tokens: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIResponse {
    pub id: String,
    pub object: String,
    pub created: u64,
    pub model: String,
    pub choices: Vec<OpenAIChoice>,
    pub usage: OpenAIUsage,
}

#[derive(Debug, thiserror::Error)]
pub enum OpenAIError {
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),

    #[error("API error: {status} - {message}")]
    Api { status: u16, message: String },

    #[error("Invalid response format: {0}")]
    InvalidResponse(String),

    #[error("Authentication failed")]
    Authentication,

    #[error("Rate limit exceeded")]
    RateLimit,

    #[error("Streaming is not supported")]
    StreamingNotSupported,
}

pub type Result<T> = std::result::Result<T, OpenAIError>;

impl OpenAIAdapter {
    /// Create a new OpenAI adapter with API key
    pub fn new(api_key: String) -> Self {
        Self {
            client: Client::new(),
            api_key: Arc::new(api_key),
            base_url: Arc::new("https://api.openai.com/v1".to_string()),
        }
    }

    /// Create a new OpenAI adapter with custom base URL
    pub fn with_base_url(api_key: String, base_url: String) -> Self {
        Self {
            client: Client::new(),
            api_key: Arc::new(api_key),
            base_url: Arc::new(base_url),
        }
    }

    /// Send a chat completion request to OpenAI
    #[instrument(skip(self), fields(model = %request.model))]
    pub async fn chat_completion(&self, request: OpenAIRequest) -> Result<OpenAIResponse> {
        if request.stream == Some(true) {
            return Err(OpenAIError::StreamingNotSupported);
        }

        let url = format!("{}/chat/completions", self.base_url);

        info!("Sending chat completion request to OpenAI");

        let response = self
            .client
            .post(&url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await?;

        let status = response.status();

        if !status.is_success() {
            let error_text = response.text().await.unwrap_or_default();
            warn!("OpenAI API request failed with status: {}", status);

            match status.as_u16() {
                401 => return Err(OpenAIError::Authentication),
                429 => return Err(OpenAIError::RateLimit),
                _ => return Err(OpenAIError::Api {
                    status: status.as_u16(),
                    message: error_text,
                }),
            }
        }

        let openai_response: OpenAIResponse = response.json().await?;
        info!(
            "Received OpenAI response with {} choices, {} total tokens",
            openai_response.choices.len(),
            openai_response.usage.total_tokens
        );

        Ok(openai_response)
    }

    /// Convert OpenAI response to a Kodus event
    pub fn response_to_event(&self, response: &OpenAIResponse, source: String) -> Event {
        let payload = serde_json::to_vec(response)
            .unwrap_or_else(|_| b"{\"error\": \"failed to serialize response\"}".to_vec());

        Event::new(payload, source)
            .with_priority(Priority::Normal)
            .with_tag("adapter".to_string(), "openai".to_string())
            .with_tag("model".to_string(), response.model.clone())
            .with_tag("openai_response_id".to_string(), response.id.clone())
    }

    /// Convert a Kodus event to OpenAI request
    pub fn event_to_request(&self, event: &Event) -> Result<OpenAIRequest> {
        let request: OpenAIRequest = serde_json::from_slice(&event.payload)
            .map_err(|e| OpenAIError::InvalidResponse(format!("Invalid request format: {}", e)))?;

        Ok(request)
    }

    /// Process an event containing an OpenAI request and return response event
    #[instrument(skip(self, event), fields(event_id = %event.id, source = %event.metadata.source))]
    pub async fn process_event(&self, event: Event) -> Result<Event> {
        let request = self.event_to_request(&event)?;
        let response = self.chat_completion(request).await?;
        let response_event = self.response_to_event(&response, format!("openai-response-{}", event.id));

        Ok(response_event)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kodus_core::queue::EventMetadata;

    #[test]
    fn test_openai_request_serialization() {
        let request = OpenAIRequest {
            model: "gpt-3.5-turbo".to_string(),
            messages: vec![OpenAIMessage {
                role: "user".to_string(),
                content: "Hello!".to_string(),
            }],
            max_tokens: Some(100),
            temperature: Some(0.7),
            stream: None,
        };

        let json = serde_json::to_string(&request).unwrap();
        assert!(json.contains("gpt-3.5-turbo"));
        assert!(json.contains("Hello!"));
    }

    #[test]
    fn test_response_to_event() {
        let adapter = OpenAIAdapter::new("test-key".to_string());

        let response = OpenAIResponse {
            id: "test-id".to_string(),
            object: "chat.completion".to_string(),
            created: 1234567890,
            model: "gpt-3.5-turbo".to_string(),
            choices: vec![OpenAIChoice {
                index: 0,
                message: OpenAIMessage {
                    role: "assistant".to_string(),
                    content: "Hello back!".to_string(),
                },
                finish_reason: Some("stop".to_string()),
            }],
            usage: OpenAIUsage {
                prompt_tokens: 10,
                completion_tokens: 20,
                total_tokens: 30,
            },
        };

        let event = adapter.response_to_event(&response, "test-source".to_string());

        assert_eq!(event.metadata.source, "test-source");
        assert!(event.metadata.tags.contains_key("adapter"));
        assert_eq!(event.metadata.tags.get("adapter").unwrap(), "openai");
        assert_eq!(event.metadata.tags.get("model").unwrap(), "gpt-3.5-turbo");
    }

    #[tokio::test]
    async fn test_streaming_request_rejected() {
        let adapter = OpenAIAdapter::new("test-key".to_string());

        let request = OpenAIRequest {
            model: "gpt-3.5-turbo".to_string(),
            messages: vec![OpenAIMessage {
                role: "user".to_string(),
                content: "Hello!".to_string(),
            }],
            max_tokens: Some(100),
            temperature: Some(0.7),
            stream: Some(true),
        };

        let result = adapter.chat_completion(request).await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), OpenAIError::StreamingNotSupported));
    }
}
