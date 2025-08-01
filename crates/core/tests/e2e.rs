use kodus_core::{queue::{new_queue, Event}, store::DurableStore};

#[tokio::test]
async fn roundtrip() {
    // fila
    let (tx, mut rx) = new_queue(1);
    let event = Event::new(b"ping".to_vec(), "test".to_string());
    tx.send(event).await.unwrap();
    let received = rx.recv().await.unwrap();
    assert_eq!(received.payload, b"ping");

    // store
    let store = DurableStore::open("target/testdb").unwrap();
    let id = store.persist_event(&received).await.unwrap();
    assert!(store.ack_event(id).unwrap().is_some());
}
