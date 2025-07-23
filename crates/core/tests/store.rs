use kodus_core::store::DurableStore; // import do tipo
use tempfile::tempdir; // precisa da dependência

#[test]
fn round_trip() {
    let dir = tempdir().unwrap();
    let store = DurableStore::open(dir.path().to_str().unwrap()).unwrap();

    let data = b"ping";
    let id = store.persist(data).unwrap();
    assert!(store.ack(id).unwrap().is_some()); // nova chamada ack
}
