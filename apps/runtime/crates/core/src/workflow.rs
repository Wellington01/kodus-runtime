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

    /// Execute workflow using the definition's retry policy and error handling.
    /// On repeated failure and if DLQ is enabled, sends a DeadLetterEvent to the provided DLQ sender.
    pub async fn execute_workflow_with_retry(
        &self,
        workflow_id: Uuid,
        mut event: Event,
        dlq: Option<&crate::queue::DeadLetterSender>,
    ) -> Result<Event> {
        use std::time::Duration;
        use crate::queue::DeadLetterEvent;

        let workflow = self.workflows.get(&workflow_id)
            .ok_or_else(|| anyhow::anyhow!("Workflow not found: {}", workflow_id))?;

        let retry_policy = workflow.retry_policy.clone();
        let dlq_enabled = workflow.error_handling.dead_letter_queue;

        loop {
            match self.execute_workflow(workflow_id, event.clone()).await {
                Ok(out) => return Ok(out),
                Err(e) => {
                    if event.is_dead_letter(retry_policy.max_retries) {
                        if dlq_enabled {
                            if let Some(sender) = dlq {
                                let dle = DeadLetterEvent::new(event.clone(), format!("{}", e));
                                let _ = sender.send(dle).await;
                            }
                        }
                        return Err(e);
                    } else {
                        event.increment_retry();
                        let delay_ms = retry_policy.calculate_delay(event.retry_count);
                        tokio::time::sleep(Duration::from_millis(delay_ms)).await;
                    }
                }
            }
        }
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
    last_step_id: Option<String>,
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
            last_step_id: None,
        }
    }

    pub fn with_description(mut self, description: String) -> Self {
        self.description = Some(description);
        self
    }

    pub fn add_transform_step(mut self, name: String, config: HashMap<String, serde_json::Value>) -> Self {
        let new_id = Uuid::new_v4().to_string();
        if let Some(prev_id) = self.last_step_id.clone() {
            if let Some(prev) = self.steps.iter_mut().find(|s| s.id == prev_id) {
                prev.next_step = Some(new_id.clone());
            }
        }
        self.steps.push(WorkflowStep {
            id: new_id.clone(),
            name,
            step_type: StepType::Transform,
            config,
            next_step: None,
            error_step: None,
        });
        self.last_step_id = Some(new_id);
        self
    }

    pub fn add_filter_step(mut self, name: String, filter_tag: String) -> Self {
        let mut config = HashMap::new();
        config.insert("filter_tag".to_string(), serde_json::Value::String(filter_tag));
        
        let new_id = Uuid::new_v4().to_string();
        if let Some(prev_id) = self.last_step_id.clone() {
            if let Some(prev) = self.steps.iter_mut().find(|s| s.id == prev_id) {
                prev.next_step = Some(new_id.clone());
            }
        }
        self.steps.push(WorkflowStep {
            id: new_id.clone(),
            name,
            step_type: StepType::Filter,
            config,
            next_step: None,
            error_step: None,
        });
        self.last_step_id = Some(new_id);
        self
    }

    pub fn add_delay_step(mut self, name: String, delay_ms: u64) -> Self {
        let mut config = HashMap::new();
        config.insert("delay_ms".to_string(), serde_json::Value::Number(serde_json::Number::from(delay_ms)));
        
        let new_id = Uuid::new_v4().to_string();
        if let Some(prev_id) = self.last_step_id.clone() {
            if let Some(prev) = self.steps.iter_mut().find(|s| s.id == prev_id) {
                prev.next_step = Some(new_id.clone());
            }
        }
        self.steps.push(WorkflowStep {
            id: new_id.clone(),
            name,
            step_type: StepType::Delay,
            config,
            next_step: None,
            error_step: None,
        });
        self.last_step_id = Some(new_id);
        self
    }

    pub fn add_route_step(mut self, name: String, route_to: String) -> Self {
        let mut config = HashMap::new();
        config.insert("route_to".to_string(), serde_json::Value::String(route_to));

        let new_id = Uuid::new_v4().to_string();
        if let Some(prev_id) = self.last_step_id.clone() {
            if let Some(prev) = self.steps.iter_mut().find(|s| s.id == prev_id) {
                prev.next_step = Some(new_id.clone());
            }
        }
        self.steps.push(WorkflowStep {
            id: new_id.clone(),
            name,
            step_type: StepType::Route,
            config,
            next_step: None,
            error_step: None,
        });
        self.last_step_id = Some(new_id);
        self
    }

    pub fn add_external_call_step(mut self, name: String) -> Self {
        let config = HashMap::new();
        let new_id = Uuid::new_v4().to_string();
        if let Some(prev_id) = self.last_step_id.clone() {
            if let Some(prev) = self.steps.iter_mut().find(|s| s.id == prev_id) {
                prev.next_step = Some(new_id.clone());
            }
        }
        self.steps.push(WorkflowStep {
            id: new_id.clone(),
            name,
            step_type: StepType::ExternalCall,
            config,
            next_step: None,
            error_step: None,
        });
        self.last_step_id = Some(new_id);
        self
    }

    pub fn add_condition_step(mut self, name: String, condition: String) -> Self {
        let mut config = HashMap::new();
        config.insert("condition".to_string(), serde_json::Value::String(condition));

        let new_id = Uuid::new_v4().to_string();
        if let Some(prev_id) = self.last_step_id.clone() {
            if let Some(prev) = self.steps.iter_mut().find(|s| s.id == prev_id) {
                prev.next_step = Some(new_id.clone());
            }
        }
        self.steps.push(WorkflowStep {
            id: new_id.clone(),
            name,
            step_type: StepType::Condition,
            config,
            next_step: None,
            error_step: None,
        });
        self.last_step_id = Some(new_id);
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
