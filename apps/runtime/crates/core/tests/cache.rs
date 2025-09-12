use kodus_core::store::{DurableStore, CachedStore};
use kodus_core::queue::Event;
use tempfile::tempdir;

#[tokio::test]
async fn cached_store_get_event_is_nondestructive() {
    let dir = tempdir().unwrap();
    let store = DurableStore::open(dir.path().to_str().unwrap()).unwrap();
    let cached = CachedStore::new(store.clone());

    let ev = Event::new(b"payload".to_vec(), "svc".to_string());
    let id = store.persist_event(&ev).await.unwrap();

    // Primeira leitura: cache miss → carrega do store
    let got = cached.get_event(id).await.unwrap();
    assert!(got.is_some());

    // Segunda leitura: cache hit
    let got2 = cached.get_event(id).await.unwrap();
    assert!(got2.is_some());

    // Evento ainda existe no store (ack retorna Some)
    assert!(store.ack_event(id).unwrap().is_some());
}


