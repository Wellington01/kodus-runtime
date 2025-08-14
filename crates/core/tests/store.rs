use kodus_core::{store::DurableStore, queue::Event};
use tempfile::tempdir;

#[tokio::test]
async fn test_persist_and_ack_event() {
    let dir = tempdir().unwrap();
    let store = DurableStore::open(dir.path().to_str().unwrap()).unwrap();

    // Criar evento com metadata
    let event = Event::new(
        b"test data".to_vec(),
        "test-service".to_string(),
    );

    // Persistir evento
    let id = store.persist_event(&event).await.unwrap();
    
    // Verificar que o evento foi persistido
    let retrieved = store.ack_event(id).unwrap();
    assert!(retrieved.is_some());
    
    let retrieved_event = retrieved.unwrap();
    assert_eq!(retrieved_event.payload, b"test data");
    assert_eq!(retrieved_event.metadata.source, "test-service");
}

#[tokio::test]
async fn replay_and_read_event_are_consistent() {
    let dir = tempdir().unwrap();
    let store = DurableStore::open(dir.path().to_str().unwrap()).unwrap();

    let ev1 = Event::new(b"a".to_vec(), "s1".to_string());
    let ev2 = Event::new(b"b".to_vec(), "s2".to_string());
    let id1 = store.persist_event(&ev1).await.unwrap();
    let id2 = store.persist_event(&ev2).await.unwrap();

    let mut found_ids = vec![];
    for item in store.replay_events() {
        let (id, event) = item.unwrap();
        found_ids.push(id);
        // read_event deve retornar o mesmo conteúdo sem remover
        let read_back = store.read_event(id).unwrap().unwrap();
        assert_eq!(read_back.payload, event.payload);
    }
    assert!(found_ids.contains(&id1) && found_ids.contains(&id2));
}

#[tokio::test]
async fn ack_of_nonexistent_event_returns_none() {
    use uuid::Uuid;
    let dir = tempdir().unwrap();
    let store = DurableStore::open(dir.path().to_str().unwrap()).unwrap();

    let random_id = Uuid::new_v4();
    let res = store.ack_event(random_id).unwrap();
    assert!(res.is_none());
}

#[tokio::test]
async fn test_persist_batch() {
    let dir = tempdir().unwrap();
    let store = DurableStore::open(dir.path().to_str().unwrap()).unwrap();

    // Criar múltiplos eventos
    let events = vec![
        Event::new(b"event1".to_vec(), "service1".to_string()),
        Event::new(b"event2".to_vec(), "service2".to_string()),
        Event::new(b"event3".to_vec(), "service3".to_string()),
    ];

    // Persistir em batch
    let ids = store.persist_batch(events).await.unwrap();
    assert_eq!(ids.len(), 3);

    // Verificar que todos foram persistidos
    for id in ids {
        let event = store.ack_event(id).unwrap();
        assert!(event.is_some());
    }
}

#[tokio::test]
async fn test_find_by_source() {
    let dir = tempdir().unwrap();
    let store = DurableStore::open(dir.path().to_str().unwrap()).unwrap();

    // Persistir eventos de diferentes sources
    let event1 = Event::new(b"data1".to_vec(), "service-a".to_string());
    let event2 = Event::new(b"data2".to_vec(), "service-b".to_string());
    let event3 = Event::new(b"data3".to_vec(), "service-a".to_string());

    let _id1 = store.persist_event(&event1).await.unwrap();
    let _id2 = store.persist_event(&event2).await.unwrap();
    let _id3 = store.persist_event(&event3).await.unwrap();

    // Buscar por source
    let service_a_events = store.find_by_source("service-a").unwrap();
    assert_eq!(service_a_events.len(), 2);

    let service_b_events = store.find_by_source("service-b").unwrap();
    assert_eq!(service_b_events.len(), 1);
}

#[tokio::test]
async fn test_find_by_correlation_id_index() {
    use uuid::Uuid;
    let dir = tempdir().unwrap();
    let store = DurableStore::open(dir.path().to_str().unwrap()).unwrap();

    let cid = Uuid::new_v4();
    let mut ev1 = Event::new(b"a".to_vec(), "svc".to_string());
    ev1.metadata.correlation_id = Some(cid);
    let _ = store.persist_event(&ev1).await.unwrap();

    let evts = store.find_by_correlation_id(cid).unwrap();
    assert_eq!(evts.len(), 1);
}


#[test]
fn test_stats() {
    let dir = tempdir().unwrap();
    let store = DurableStore::open(dir.path().to_str().unwrap()).unwrap();

    let stats = store.stats().unwrap();
    assert_eq!(stats.total_events, 0);
}

#[tokio::test]
async fn test_ack_cleans_indexes() {
    use uuid::Uuid;
    let dir = tempdir().unwrap();
    let store = DurableStore::open(dir.path().to_str().unwrap()).unwrap();

    let mut ev = Event::new(b"x".to_vec(), "svc-x".to_string());
    let cid = Uuid::new_v4();
    ev.metadata.correlation_id = Some(cid);
    let id = store.persist_event(&ev).await.unwrap();

    assert_eq!(store.find_by_source("svc-x").unwrap().len(), 1);
    assert_eq!(store.find_by_correlation_id(cid).unwrap().len(), 1);

    let _ = store.ack(id).unwrap();
    assert_eq!(store.find_by_source("svc-x").unwrap().len(), 0);
    assert_eq!(store.find_by_correlation_id(cid).unwrap().len(), 0);
}
