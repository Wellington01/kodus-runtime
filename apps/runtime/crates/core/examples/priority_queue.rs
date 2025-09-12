use kodus_core::queue::{new_priority_queue, Event, Priority};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let (tx, mut rx) = new_priority_queue(16);

    // Enfileirar eventos com diferentes prioridades
    let s1 = tx.clone();
    let s2 = tx.clone();
    let s3 = tx.clone();
    let s4 = tx.clone();

    let f_low = tokio::spawn(async move {
        let ev = Event::new(b"low".to_vec(), "priority-example".to_string())
            .with_priority(Priority::Low);
        let _ = s1.send(ev).await;
    });

    let f_high = tokio::spawn(async move {
        let ev = Event::new(b"high".to_vec(), "priority-example".to_string())
            .with_priority(Priority::High);
        let _ = s2.send(ev).await;
    });

    let f_critical = tokio::spawn(async move {
        let ev = Event::new(b"critical".to_vec(), "priority-example".to_string())
            .with_priority(Priority::Critical);
        let _ = s3.send(ev).await;
    });

    let f_normal = tokio::spawn(async move {
        let ev = Event::new(b"normal".to_vec(), "priority-example".to_string())
            .with_priority(Priority::Normal);
        let _ = s4.send(ev).await;
    });

    let _ = tokio::join!(f_low, f_high, f_critical, f_normal);

    // Consumir na ordem de prioridade (Critical > High > Normal > Low)
    for _ in 0..4 {
        if let Some(ev) = rx.recv().await {
            println!(
                "received priority={:?} payload={}",
                ev.priority,
                String::from_utf8_lossy(&ev.payload)
            );
        }
    }

    Ok(())
}


