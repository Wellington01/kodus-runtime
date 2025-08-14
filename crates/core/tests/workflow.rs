use kodus_core::{
    store::DurableStore,
    workflow::{WorkflowBuilder, WorkflowEngine, ErrorHandling, WorkflowDefinition, WorkflowStep, StepType},
    queue::{Event, Priority},
};
use tempfile::tempdir;

#[tokio::test]
async fn workflow_happy_path() {
    let dir = tempdir().unwrap();
    let store = DurableStore::open(dir.path().to_str().unwrap()).unwrap();
    let mut engine = WorkflowEngine::new(store);

    let wf = WorkflowBuilder::new("wf".to_string())
        .with_error_handling(ErrorHandling { max_retries: 1, dead_letter_queue: true, error_step: None })
        .add_transform_step("t1".to_string(), Default::default())
        .build();
    let id = wf.id;
    engine.register_workflow(wf);

    let ev = Event::new(b"p".to_vec(), "s".to_string()).with_priority(Priority::Normal);
    let out = engine.execute_workflow(id, ev).await.unwrap();
    assert!(out.metadata.tags.get("processed_by").is_some());
}

#[tokio::test]
async fn workflow_filter_blocks_event() {
    let dir = tempdir().unwrap();
    let store = DurableStore::open(dir.path().to_str().unwrap()).unwrap();
    let mut engine = WorkflowEngine::new(store);

    // Workflow com filtro exigindo a tag "required"
    let wf = WorkflowBuilder::new("wf-filter".to_string())
        .add_filter_step("must-have-required-tag".to_string(), "required".to_string())
        .build();
    let id = wf.id;
    engine.register_workflow(wf);

    // Evento sem a tag -> deve falhar
    let ev = Event::new(b"p".to_vec(), "s".to_string());
    let err = engine.execute_workflow(id, ev).await.err().expect("should fail");
    assert!(format!("{}", err).contains("filtered out"));
}

#[tokio::test]
async fn workflow_condition_blocks_event() {
    use uuid::Uuid;
    let dir = tempdir().unwrap();
    let store = DurableStore::open(dir.path().to_str().unwrap()).unwrap();
    let mut engine = WorkflowEngine::new(store);

    // Define manualmente workflow com StepType::Condition (builder não tem helper)
    let wf = WorkflowDefinition {
        id: Uuid::new_v4(),
        name: "wf-condition".to_string(),
        description: None,
        steps: vec![WorkflowStep {
            id: "cond1".to_string(),
            name: "needs-user-id".to_string(),
            step_type: StepType::Condition,
            config: {
                let mut m = std::collections::HashMap::new();
                m.insert("condition".to_string(), serde_json::Value::String("has_user_id".to_string()));
                m
            },
            next_step: None,
            error_step: None,
        }],
        error_handling: ErrorHandling::default(),
        retry_policy: kodus_core::queue::RetryPolicy::default(),
    };

    let id = wf.id;
    engine.register_workflow(wf);

    let ev = Event::new(b"p".to_vec(), "s".to_string()); // sem user_id
    let err = engine.execute_workflow(id, ev).await.err().expect("should fail");
    assert!(format!("{}", err).contains("no user_id"));
}


