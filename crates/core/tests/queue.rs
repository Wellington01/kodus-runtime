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


