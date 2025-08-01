#[tokio::main]
async fn main() -> anyhow::Result<()> {
    use kodus_core::{queue::*, store::DurableStore};
    let store = DurableStore::open("data")?;
    let (tx, mut rx) = new_queue(1024);

    tokio::spawn(async move {
        let event = Event::new(vec![1, 2, 3], "basic-example".to_string());
        tx.send(event).await.unwrap();
    });

    while let Some(ev) = rx.recv().await {
        store.persist_event(&ev).await?;
        println!("persistido!");
        break;
    }
    Ok(())
}
