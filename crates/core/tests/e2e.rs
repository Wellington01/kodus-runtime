use kodus_core::{queue::new_queue, store::DurableStore};

#[tokio::test]
async fn roundtrip() {
    // fila
    let (tx, mut rx) = new_queue(1);
    tx.send(b"ping".to_vec()).await.unwrap();
    assert_eq!(rx.recv().await.unwrap(), b"ping");

    // store
    let store = DurableStore::open("target/testdb").unwrap();
    let id = store.persist(b"data").unwrap();
    assert!(store.ack(id).unwrap().is_some());
}
