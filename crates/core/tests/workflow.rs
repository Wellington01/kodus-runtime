use kodus_core::{
    store::DurableStore,
    workflow::{WorkflowBuilder, WorkflowEngine, ErrorHandling},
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


