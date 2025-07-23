#[tokio::main]
async fn main() -> anyhow::Result<()> {
    use kodus_core::{queue::*, store::DurableStore};
    let store = DurableStore::open("data")?;
    let (tx, mut rx) = new_queue(1024);

    tokio::spawn(async move {
        tx.send(vec![1, 2, 3]).await.unwrap();
    });

    while let Some(ev) = rx.recv().await {
        store.persist(&ev)?;
        println!("persistido!");
        break;
    }
    Ok(())
}
