use kodus_core::{
    store::DurableStore,
    workflow::{WorkflowBuilder, WorkflowEngine, ErrorHandling, WorkflowDefinition, WorkflowStep, StepType},
    queue::{Event, Priority, new_dead_letter_queue},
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
async fn workflow_route_external_and_delay() {
    use std::time::Instant;
    let dir = tempdir().unwrap();
    let store = DurableStore::open(dir.path().to_str().unwrap()).unwrap();
    let mut engine = WorkflowEngine::new(store);

    // Construção manual do workflow para usar Route, ExternalCall e Delay
    use uuid::Uuid;
    let steps = vec![
        WorkflowStep {
            id: "route".to_string(),
            name: "router".to_string(),
            step_type: StepType::Route,
            config: {
                let mut m = std::collections::HashMap::new();
                m.insert("route_to".to_string(), serde_json::Value::String("path-a".to_string()));
                m
            },
            next_step: Some("ext".to_string()),
            error_step: None,
        },
        WorkflowStep {
            id: "ext".to_string(),
            name: "external".to_string(),
            step_type: StepType::ExternalCall,
            config: Default::default(),
            next_step: Some("delay".to_string()),
            error_step: None,
        },
        WorkflowStep {
            id: "delay".to_string(),
            name: "wait".to_string(),
            step_type: StepType::Delay,
            config: {
                let mut m = std::collections::HashMap::new();
                m.insert("delay_ms".to_string(), serde_json::Value::Number(50u64.into()));
                m
            },
            next_step: None,
            error_step: None,
        },
    ];

    let wf = WorkflowDefinition {
        id: Uuid::new_v4(),
        name: "wf-route-ext-delay".to_string(),
        description: None,
        steps,
        error_handling: ErrorHandling::default(),
        retry_policy: kodus_core::queue::RetryPolicy::default(),
    };
    let id = wf.id;
    engine.register_workflow(wf);

    let ev = Event::new(b"p".to_vec(), "s".to_string()).with_priority(Priority::Normal);
    let start = Instant::now();
    let out = engine.execute_workflow(id, ev).await.unwrap();
    assert_eq!(out.metadata.tags.get("routed_to").map(|s| s.as_str()), Some("path-a"));
    assert_eq!(out.metadata.tags.get("external_call").map(|s| s.as_str()), Some("completed"));
    assert!(start.elapsed().as_millis() >= 40); // margem pequena para flutuações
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

#[tokio::test]
async fn builder_auto_chains_steps_in_order() {
    let dir = tempdir().unwrap();
    let store = DurableStore::open(dir.path().to_str().unwrap()).unwrap();
    let mut engine = WorkflowEngine::new(store);

    // Usa os novos helpers do builder com auto-encadeamento
    let wf = WorkflowBuilder::new("wf-chain".to_string())
        .add_route_step("router".to_string(), "A".to_string())
        .add_external_call_step("call".to_string())
        .add_delay_step("sleep".to_string(), 10)
        .add_transform_step("transform".to_string(), Default::default())
        .build();

    let id = wf.id;
    engine.register_workflow(wf);

    let ev = Event::new(b"p".to_vec(), "s".to_string()).with_priority(Priority::Normal);
    let out = engine.execute_workflow(id, ev).await.unwrap();
    // Efeitos esperados de cada passo
    assert_eq!(out.metadata.tags.get("routed_to").map(|s| s.as_str()), Some("A"));
    assert_eq!(out.metadata.tags.get("external_call").map(|s| s.as_str()), Some("completed"));
    assert!(out.metadata.tags.get("processed_by").is_some());
}

#[tokio::test]
async fn execute_with_retry_and_dlq() {
    use uuid::Uuid;
    let dir = tempdir().unwrap();
    let store = DurableStore::open(dir.path().to_str().unwrap()).unwrap();
    let mut engine = WorkflowEngine::new(store);

    // Cria um workflow com uma condição impossível de passar
    let wf = WorkflowDefinition {
        id: Uuid::new_v4(),
        name: "wf-retry-dlq".to_string(),
        description: None,
        steps: vec![WorkflowStep {
            id: "cond".to_string(),
            name: "needs-correlation".to_string(),
            step_type: StepType::Condition,
            config: {
                let mut m = std::collections::HashMap::new();
                m.insert("condition".to_string(), serde_json::Value::String("has_correlation_id".to_string()));
                m
            },
            next_step: None,
            error_step: None,
        }],
        error_handling: ErrorHandling { max_retries: 1, dead_letter_queue: true, error_step: None },
        retry_policy: kodus_core::queue::RetryPolicy { max_retries: 1, initial_delay_ms: 1, max_delay_ms: 10, backoff_multiplier: 2.0 },
    };
    let id = wf.id;
    engine.register_workflow(wf);

    let (dlq_tx, mut dlq_rx) = new_dead_letter_queue(10);

    let ev = Event::new(b"p".to_vec(), "s".to_string()); // sem correlation_id
    let res = engine.execute_workflow_with_retry(id, ev, Some(&dlq_tx)).await;
    assert!(res.is_err());

    // Deve ter um item na DLQ
    let dle = dlq_rx.try_recv().expect("dlq should contain one item");
    assert!(dle.failure_reason.contains("Condition failed"));
}


