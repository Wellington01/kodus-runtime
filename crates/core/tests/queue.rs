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


