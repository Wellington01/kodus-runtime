use napi_derive::napi;
use kodus_core::{
    queue::{Event, Priority},
    store::DurableStore,
    workflow::{WorkflowBuilder, WorkflowEngine},
};
use std::sync::Arc;
use tokio::sync::RwLock;

#[napi]
pub struct KodusRuntime {
    store: Arc<RwLock<DurableStore>>,
    workflow_engine: Arc<RwLock<WorkflowEngine>>,
}

#[napi]
impl KodusRuntime {
    #[napi(constructor)]
    pub fn new(data_dir: String) -> Result<Self, napi::Error> {
        let store = DurableStore::open(&data_dir)
            .map_err(|e| napi::Error::from_reason(format!("Failed to open store: {}", e)))?;

        let workflow_engine = WorkflowEngine::new(store.clone());

        Ok(Self {
            store: Arc::new(RwLock::new(store)),
            workflow_engine: Arc::new(RwLock::new(workflow_engine)),
        })
    }

    #[napi]
    pub async fn persist_event(&self, payload: Vec<u8>, source: String) -> Result<String, napi::Error> {
        let event = Event::new(payload, source);
        let store = self.store.read().await;
        let id = store.persist_event(&event).await
            .map_err(|e| napi::Error::from_reason(format!("Failed to persist event: {}", e)))?;
        Ok(id.to_string())
    }

    #[napi]
    pub async fn persist_event_with_metadata(
        &self, 
        payload: Vec<u8>, 
        source: String,
        priority: Option<u8>,
        user_id: Option<String>,
        correlation_id: Option<String>,
        tags: Option<Vec<(String, String)>>,
    ) -> Result<String, napi::Error> {
        let mut event = Event::new(payload, source);
        
        if let Some(p) = priority {
            event.priority = match p {
                0 => Priority::Low,
                1 => Priority::Normal,
                2 => Priority::High,
                3 => Priority::Critical,
                _ => Priority::Normal,
            };
        }
        
        if let Some(uid) = user_id {
            event.metadata.user_id = Some(uid);
        }
        
        if let Some(cid) = correlation_id {
            event.metadata.correlation_id = Some(
                uuid::Uuid::parse_str(&cid)
                    .map_err(|e| napi::Error::from_reason(format!("Invalid correlation_id: {}", e)))?
            );
        }
        
        if let Some(tag_list) = tags {
            for (key, value) in tag_list {
                event.metadata.tags.insert(key, value);
            }
        }
        
        let store = self.store.read().await;
        let id = store.persist_event(&event).await
            .map_err(|e| napi::Error::from_reason(format!("Failed to persist event: {}", e)))?;
        Ok(id.to_string())
    }

    #[napi]
    pub async fn find_events_by_source(&self, source: String) -> Result<Vec<EventData>, napi::Error> {
        let store = self.store.read().await;
        let events = store.find_by_source(&source)
            .map_err(|e| napi::Error::from_reason(format!("Failed to find events: {}", e)))?;
        
        Ok(events.into_iter().map(|(id, event)| EventData {
            id: id.to_string(),
            payload: event.payload,
            source: event.metadata.source,
            priority: event.priority as u8,
            user_id: event.metadata.user_id,
            correlation_id: event.metadata.correlation_id.map(|id| id.to_string()),
            tags: event.metadata.tags.into_iter().collect(),
            timestamp: event.timestamp.to_rfc3339(),
            retry_count: event.retry_count,
        }).collect())
    }

    #[napi]
    pub async fn get_stats(&self) -> Result<Stats, napi::Error> {
        let store = self.store.read().await;
        let stats = store.stats()
            .map_err(|e| napi::Error::from_reason(format!("Failed to get stats: {}", e)))?;
        
        Ok(Stats {
            total_events: stats.total_events as i64,
            tree_stats: stats.tree_stats,
        })
    }

    #[napi]
    pub async fn create_workflow(&self, name: String, description: Option<String>) -> Result<String, napi::Error> {
        let workflow = WorkflowBuilder::new(name)
            .with_description(description.unwrap_or_default())
            .add_transform_step("default-transform".to_string(), std::collections::HashMap::new())
            .build();
        
        let workflow_id = workflow.id.to_string();
        let mut engine = self.workflow_engine.write().await;
        engine.register_workflow(workflow);
        
        Ok(workflow_id)
    }

    #[napi]
    pub async fn execute_workflow(&self, workflow_id: String, event_data: EventData) -> Result<EventData, napi::Error> {
        let event = Event {
            id: uuid::Uuid::parse_str(&event_data.id)
                .map_err(|e| napi::Error::from_reason(format!("Invalid event id: {}", e)))?,
            payload: event_data.payload,
            metadata: kodus_core::queue::EventMetadata {
                source: event_data.source,
                correlation_id: event_data.correlation_id
                    .and_then(|cid| uuid::Uuid::parse_str(&cid).ok()),
                user_id: event_data.user_id,
                tags: event_data.tags.into_iter().collect(),
            },
            timestamp: chrono::DateTime::parse_from_rfc3339(&event_data.timestamp)
                .map_err(|e| napi::Error::from_reason(format!("Invalid timestamp: {}", e)))?
                .with_timezone(&chrono::Utc),
            priority: match event_data.priority {
                0 => Priority::Low,
                1 => Priority::Normal,
                2 => Priority::High,
                3 => Priority::Critical,
                _ => Priority::Normal,
            },
            retry_count: event_data.retry_count,
        };
        
        let workflow_uuid = uuid::Uuid::parse_str(&workflow_id)
            .map_err(|e| napi::Error::from_reason(format!("Invalid workflow id: {}", e)))?;
        
        let engine = self.workflow_engine.read().await;
        let processed_event = engine.execute_workflow(workflow_uuid, event).await
            .map_err(|e| napi::Error::from_reason(format!("Workflow execution failed: {}", e)))?;
        
        Ok(EventData {
            id: processed_event.id.to_string(),
            payload: processed_event.payload,
            source: processed_event.metadata.source,
            priority: processed_event.priority as u8,
            user_id: processed_event.metadata.user_id,
            correlation_id: processed_event.metadata.correlation_id.map(|id| id.to_string()),
            tags: processed_event.metadata.tags.into_iter().collect(),
            timestamp: processed_event.timestamp.to_rfc3339(),
            retry_count: processed_event.retry_count,
        })
    }
}

#[napi(object)]
pub struct EventData {
    pub id: String,
    pub payload: Vec<u8>,
    pub source: String,
    pub priority: u8,
    pub user_id: Option<String>,
    pub correlation_id: Option<String>,
    pub tags: Vec<(String, String)>,
    pub timestamp: String,
    pub retry_count: u32,
}

#[napi(object)]
pub struct Stats {
    pub total_events: i64,
    pub tree_stats: Option<String>,
}

#[napi(object)]
pub struct RetryPolicyData {
    pub max_retries: u32,
    pub initial_delay_ms: i64,
    pub max_delay_ms: i64,
    pub backoff_multiplier: f64,
}

#[napi]
pub fn create_retry_policy(
    max_retries: u32,
    initial_delay_ms: i64,
    max_delay_ms: i64,
    backoff_multiplier: f64,
) -> RetryPolicyData {
    RetryPolicyData {
        max_retries,
        initial_delay_ms,
        max_delay_ms,
        backoff_multiplier,
    }
}
