use kodus_core::queue::{new_priority_queue, Event, Priority};

#[tokio::test]
async fn test_priority_ordering() {
    let (tx, mut rx) = new_priority_queue(8);

    // Enviar em ordem aleatória
    let _ = tx.send(Event::new(b"low".to_vec(), "t".to_string()).with_priority(Priority::Low)).await;
    let _ = tx.send(Event::new(b"high".to_vec(), "t".to_string()).with_priority(Priority::High)).await;
    let _ = tx.send(Event::new(b"normal".to_vec(), "t".to_string()).with_priority(Priority::Normal)).await;
    let _ = tx.send(Event::new(b"critical".to_vec(), "t".to_string()).with_priority(Priority::Critical)).await;

    let mut received = Vec::new();
    for _ in 0..4 {
        let ev = rx.recv().await.unwrap();
        received.push(ev.priority);
    }

    assert_eq!(received, vec![Priority::Critical, Priority::High, Priority::Normal, Priority::Low]);
}

#[tokio::test]
async fn retry_policy_delay_caps() {
    use kodus_core::queue::RetryPolicy;
    let policy = RetryPolicy { max_retries: 3, initial_delay_ms: 1000, max_delay_ms: 5000, backoff_multiplier: 2.0 };
    assert_eq!(policy.calculate_delay(0), 1000);
    assert_eq!(policy.calculate_delay(1), 2000);
    assert_eq!(policy.calculate_delay(2), 4000);
    // cap at max_delay_ms
    assert_eq!(policy.calculate_delay(3), 5000);
    assert_eq!(policy.calculate_delay(10), 5000);
}


#[tokio::test]
async fn try_send_and_try_recv_respects_priority_and_capacity() {
    let (tx, mut rx) = new_priority_queue(1);

    // Enche a fila Normal
    tx.try_send(Event::new(b"n1".to_vec(), "t".to_string()).with_priority(Priority::Normal)).unwrap();
    // Segunda tentativa em Normal deve falhar por capacidade cheia
    let err = tx
        .try_send(Event::new(b"n2".to_vec(), "t".to_string()).with_priority(Priority::Normal))
        .err()
        .expect("should be full");
    match err {
        tokio::sync::mpsc::error::TrySendError::Full(_) => {}
        other => panic!("expected Full, got {:?}", other),
    }

    // Outras prioridades ainda devem aceitar
    tx.try_send(Event::new(b"l1".to_vec(), "t".to_string()).with_priority(Priority::Low)).unwrap();
    tx.try_send(Event::new(b"h1".to_vec(), "t".to_string()).with_priority(Priority::High)).unwrap();
    tx.try_send(Event::new(b"c1".to_vec(), "t".to_string()).with_priority(Priority::Critical)).unwrap();

    // try_recv deve respeitar a ordem de prioridade: Critical > High > Normal > Low
    let mut received = Vec::new();
    received.push(rx.try_recv().unwrap().priority);
    received.push(rx.try_recv().unwrap().priority);
    received.push(rx.try_recv().unwrap().priority);
    received.push(rx.try_recv().unwrap().priority);

    assert_eq!(received, vec![Priority::Critical, Priority::High, Priority::Normal, Priority::Low]);

    // Agora vazio
    assert!(rx.try_recv().is_none());
}

#[test]
fn event_builders_and_retry_logic() {
    use uuid::Uuid;

    let cid = Uuid::new_v4();
    let mut ev = Event::new(b"p".to_vec(), "src".to_string())
        .with_priority(Priority::High)
        .with_correlation_id(cid)
        .with_user_id("u1".to_string())
        .with_tag("k".to_string(), "v".to_string());

    assert_eq!(ev.priority, Priority::High);
    assert_eq!(ev.metadata.correlation_id, Some(cid));
    assert_eq!(ev.metadata.user_id.as_deref(), Some("u1"));
    assert_eq!(ev.metadata.tags.get("k").map(String::as_str), Some("v"));

    assert_eq!(ev.retry_count, 0);
    assert!(ev.should_retry(1));
    ev.increment_retry();
    assert_eq!(ev.retry_count, 1);
    assert!(ev.should_retry(2));
    assert!(!ev.is_dead_letter(2));
    ev.increment_retry();
    assert!(ev.is_dead_letter(2));
}

#[test]
fn dead_letter_event_captures_context() {
    use kodus_core::queue::DeadLetterEvent;

    let mut ev = Event::new(b"x".to_vec(), "svc".to_string()).with_priority(Priority::Low);
    ev.increment_retry();
    ev.increment_retry();
    let reason = "processing failed".to_string();
    let start = chrono::Utc::now();
    let dle = DeadLetterEvent::new(ev.clone(), reason.clone());
    assert_eq!(dle.original_event.id, ev.id);
    assert_eq!(dle.failure_reason, reason);
    assert_eq!(dle.total_retries, ev.retry_count);
    assert!(dle.failed_at >= start);
}


