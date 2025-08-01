use crate::queue::Event;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowDefinition {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub steps: Vec<WorkflowStep>,
    pub error_handling: ErrorHandling,
    pub retry_policy: crate::queue::RetryPolicy,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowStep {
    pub id: String,
    pub name: String,
    pub step_type: StepType,
    pub config: HashMap<String, serde_json::Value>,
    pub next_step: Option<String>,
    pub error_step: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum StepType {
    Transform,
    Filter,
    Route,
    ExternalCall,
    Delay,
    Condition,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorHandling {
    pub max_retries: u32,
    pub dead_letter_queue: bool,
    pub error_step: Option<String>,
}

impl Default for ErrorHandling {
    fn default() -> Self {
        Self {
            max_retries: 3,
            dead_letter_queue: true,
            error_step: None,
        }
    }
}

#[derive(Debug)]
pub struct WorkflowEngine {
    workflows: HashMap<Uuid, WorkflowDefinition>,
    pub store: crate::store::DurableStore,
}

impl WorkflowEngine {
    pub fn new(store: crate::store::DurableStore) -> Self {
        Self {
            workflows: HashMap::new(),
            store,
        }
    }

    pub fn register_workflow(&mut self, workflow: WorkflowDefinition) {
        self.workflows.insert(workflow.id, workflow);
    }

    pub async fn execute_workflow(&self, workflow_id: Uuid, event: Event) -> Result<Event> {
        let workflow = self.workflows.get(&workflow_id)
            .ok_or_else(|| anyhow::anyhow!("Workflow not found: {}", workflow_id))?;

        let mut current_event = event;
        let mut current_step = workflow.steps.first()
            .ok_or_else(|| anyhow::anyhow!("Workflow has no steps"))?;

        loop {
            // Execute current step
            current_event = self.execute_step(current_step, current_event).await?;

            // Find next step
            if let Some(next_step_id) = &current_step.next_step {
                current_step = workflow.steps.iter()
                    .find(|step| step.id == *next_step_id)
                    .ok_or_else(|| anyhow::anyhow!("Next step not found: {}", next_step_id))?;
            } else {
                break; // End of workflow
            }
        }

        Ok(current_event)
    }

    async fn execute_step(&self, step: &WorkflowStep, event: Event) -> Result<Event> {
        match &step.step_type {
            StepType::Transform => self.transform_event(step, event).await,
            StepType::Filter => self.filter_event(step, event).await,
            StepType::Route => self.route_event(step, event).await,
            StepType::ExternalCall => self.call_external(step, event).await,
            StepType::Delay => self.delay_event(step, event).await,
            StepType::Condition => self.condition_event(step, event).await,
        }
    }

    async fn transform_event(&self, step: &WorkflowStep, mut event: Event) -> Result<Event> {
        // Simple transformation - add tag to indicate processing
        event.metadata.tags.insert(
            "processed_by".to_string(),
            step.name.clone(),
        );
        Ok(event)
    }

    async fn filter_event(&self, step: &WorkflowStep, event: Event) -> Result<Event> {
        // Simple filter - check if event has specific tag
        if let Some(filter_tag) = step.config.get("filter_tag") {
            if let Some(tag_value) = filter_tag.as_str() {
                if !event.metadata.tags.contains_key(tag_value) {
                    return Err(anyhow::anyhow!("Event filtered out by {}", step.name));
                }
            }
        }
        Ok(event)
    }

    async fn route_event(&self, step: &WorkflowStep, mut event: Event) -> Result<Event> {
        // Simple routing - add routing tag
        if let Some(route_to) = step.config.get("route_to") {
            if let Some(route_value) = route_to.as_str() {
                event.metadata.tags.insert(
                    "routed_to".to_string(),
                    route_value.to_string(),
                );
            }
        }
        Ok(event)
    }

    async fn call_external(&self, _step: &WorkflowStep, event: Event) -> Result<Event> {
        // Mock external call - just add a tag
        let mut event = event;
        event.metadata.tags.insert(
            "external_call".to_string(),
            "completed".to_string(),
        );
        Ok(event)
    }

    async fn delay_event(&self, step: &WorkflowStep, event: Event) -> Result<Event> {
        // Simple delay
        if let Some(delay_ms) = step.config.get("delay_ms") {
            if let Some(delay) = delay_ms.as_u64() {
                tokio::time::sleep(tokio::time::Duration::from_millis(delay)).await;
            }
        }
        Ok(event)
    }

    async fn condition_event(&self, step: &WorkflowStep, event: Event) -> Result<Event> {
        // Simple condition check
        if let Some(condition) = step.config.get("condition") {
            if let Some(condition_value) = condition.as_str() {
                match condition_value {
                    "has_user_id" => {
                        if event.metadata.user_id.is_none() {
                            return Err(anyhow::anyhow!("Condition failed: no user_id"));
                        }
                    }
                    "has_correlation_id" => {
                        if event.metadata.correlation_id.is_none() {
                            return Err(anyhow::anyhow!("Condition failed: no correlation_id"));
                        }
                    }
                    _ => {}
                }
            }
        }
        Ok(event)
    }
}

// Workflow Builder for easy workflow creation
pub struct WorkflowBuilder {
    id: Uuid,
    name: String,
    description: Option<String>,
    steps: Vec<WorkflowStep>,
    error_handling: ErrorHandling,
    retry_policy: crate::queue::RetryPolicy,
}

impl WorkflowBuilder {
    pub fn new(name: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            name,
            description: None,
            steps: Vec::new(),
            error_handling: ErrorHandling::default(),
            retry_policy: crate::queue::RetryPolicy::default(),
        }
    }

    pub fn with_description(mut self, description: String) -> Self {
        self.description = Some(description);
        self
    }

    pub fn add_transform_step(mut self, name: String, config: HashMap<String, serde_json::Value>) -> Self {
        self.steps.push(WorkflowStep {
            id: Uuid::new_v4().to_string(),
            name,
            step_type: StepType::Transform,
            config,
            next_step: None,
            error_step: None,
        });
        self
    }

    pub fn add_filter_step(mut self, name: String, filter_tag: String) -> Self {
        let mut config = HashMap::new();
        config.insert("filter_tag".to_string(), serde_json::Value::String(filter_tag));
        
        self.steps.push(WorkflowStep {
            id: Uuid::new_v4().to_string(),
            name,
            step_type: StepType::Filter,
            config,
            next_step: None,
            error_step: None,
        });
        self
    }

    pub fn add_delay_step(mut self, name: String, delay_ms: u64) -> Self {
        let mut config = HashMap::new();
        config.insert("delay_ms".to_string(), serde_json::Value::Number(serde_json::Number::from(delay_ms)));
        
        self.steps.push(WorkflowStep {
            id: Uuid::new_v4().to_string(),
            name,
            step_type: StepType::Delay,
            config,
            next_step: None,
            error_step: None,
        });
        self
    }

    pub fn with_error_handling(mut self, error_handling: ErrorHandling) -> Self {
        self.error_handling = error_handling;
        self
    }

    pub fn with_retry_policy(mut self, retry_policy: crate::queue::RetryPolicy) -> Self {
        self.retry_policy = retry_policy;
        self
    }

    pub fn build(self) -> WorkflowDefinition {
        WorkflowDefinition {
            id: self.id,
            name: self.name,
            description: self.description,
            steps: self.steps,
            error_handling: self.error_handling,
            retry_policy: self.retry_policy,
        }
    }
}
