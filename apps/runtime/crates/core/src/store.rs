use sled::Db;
use uuid::Uuid;
use crate::queue::Event;
use std::collections::HashMap;
use tokio::sync::RwLock;
use std::sync::Arc;

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("Database error: {0}")]
    Database(#[from] sled::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Event not found: {0}")]
    EventNotFound(Uuid),
}

pub type Result<T> = std::result::Result<T, StoreError>;

#[derive(Debug, Clone)]
pub struct DurableStore {
    db: Db,
    batch_size: usize,
    compression_enabled: bool,
}

impl DurableStore {
    pub fn open(path: &str) -> sled::Result<Self> {
        // Garantir que o diretório existe
        std::fs::create_dir_all(path).map_err(|e| {
            sled::Error::Io(std::io::Error::other(e))
        })?;

        Ok(Self {
            db: sled::open(path)?,
            batch_size: 1000,
            compression_enabled: false,
        })
    }

    fn tree_events(&self) -> sled::Result<sled::Tree> { self.db.open_tree("events") }
    fn tree_idx_source(&self) -> sled::Result<sled::Tree> { self.db.open_tree("idx_source") }
    fn tree_idx_corr(&self) -> sled::Result<sled::Tree> { self.db.open_tree("idx_corr") }

    pub fn with_batch_size(mut self, batch_size: usize) -> Self {
        self.batch_size = batch_size;
        self
    }

    pub fn with_compression(mut self, enabled: bool) -> Self {
        self.compression_enabled = enabled;
        self
    }

    // Síncrono para compatibilidade
    pub fn persist(&self, payload: &[u8]) -> sled::Result<Uuid> {
        let id = Uuid::new_v4();
        self.db.insert(id.as_bytes(), payload)?;
        self.db.flush()?;
        Ok(id)
    }

    // Assíncrono - nova API
    pub async fn persist_async(&self, payload: &[u8]) -> Result<Uuid> {
        let id = Uuid::new_v4();
        self.db.insert(id.as_bytes(), payload)?;
        self.db.flush_async().await?;
        Ok(id)
    }

    // Persistir eventos tipados
    pub async fn persist_event(&self, event: &Event) -> Result<Uuid> {
        let id = Uuid::new_v4();
        self.persist_event_inner(event, &id).await?;
        Ok(id)
    }

    async fn persist_event_inner(&self, event: &Event, id: &Uuid) -> Result<()> {
        let serialized = serde_json::to_vec(event)?;

        // Gravar corpo do evento em árvore dedicada
        let events = self.tree_events()?;
        events.insert(id.as_bytes(), serialized)?;

        // Índice por source
        let idx_source = self.tree_idx_source()?;
        let mut key = Vec::with_capacity(36 + 16);
        key.extend_from_slice(event.metadata.source.as_bytes());
        key.push(0xFF);
        key.extend_from_slice(id.as_bytes());
        idx_source.insert(key, &[])?;

        // Índice por correlation_id (se houver)
        if let Some(cid) = event.metadata.correlation_id {
            let idx_corr = self.tree_idx_corr()?;
            let mut key = Vec::with_capacity(16 + 16);
            key.extend_from_slice(cid.as_bytes());
            key.extend_from_slice(id.as_bytes());
            idx_corr.insert(key, &[])?;
        }

        self.db.flush_async().await?;
        Ok(())
    }

    // Batching para performance
    pub async fn persist_batch(&self, events: Vec<Event>) -> Result<Vec<Uuid>> {
        let mut ids = Vec::with_capacity(events.len());
        let events_tree = self.tree_events()?;
        let idx_source = self.tree_idx_source()?;
        let idx_corr = self.tree_idx_corr()?;

        for event in events {
            let id = Uuid::new_v4();
            let serialized = serde_json::to_vec(&event)?;
            events_tree.insert(id.as_bytes(), serialized)?;

            // source index
            let mut s_key = Vec::with_capacity(event.metadata.source.len() + 1 + 16);
            s_key.extend_from_slice(event.metadata.source.as_bytes());
            s_key.push(0xFF);
            s_key.extend_from_slice(id.as_bytes());
            idx_source.insert(s_key, &[])?;

            // correlation index
            if let Some(cid) = event.metadata.correlation_id {
                let mut c_key = Vec::with_capacity(16 + 16);
                c_key.extend_from_slice(cid.as_bytes());
                c_key.extend_from_slice(id.as_bytes());
                idx_corr.insert(c_key, &[])?;
            }

            ids.push(id);
        }

        self.db.flush_async().await?;
        Ok(ids)
    }

    pub fn replay(&self) -> impl Iterator<Item = sled::Result<(Uuid, Vec<u8>)>> + '_ {
        self.tree_events()
            .into_iter()
            .flat_map(|tree| tree.iter())
            .filter_map(|res| match res {
                Ok((k, v)) => match Uuid::from_slice(&k) {
                    Ok(id) => Some(Ok((id, v.to_vec()))),
                    Err(_) => None,
                },
                Err(e) => Some(Err(e)),
            })
    }

    // Replay com deserialização de eventos
    pub fn replay_events(&self) -> impl Iterator<Item = Result<(Uuid, Event)>> + '_ {
        self.replay().map(|res| {
            res.map_err(StoreError::from)
                .and_then(|(id, data)| {
                    serde_json::from_slice(&data)
                        .map(|event| (id, event))
                        .map_err(StoreError::from)
                })
        })
    }

    pub fn ack(&self, id: Uuid) -> sled::Result<Option<Vec<u8>>> {
        let events = self.tree_events()?;
        // remover índices
        if let Some(data) = events.get(id.as_bytes())? {
            if let Ok(event) = serde_json::from_slice::<Event>(&data) {
                let idx_source = self.tree_idx_source()?;
                let mut key = Vec::new();
                key.extend_from_slice(event.metadata.source.as_bytes());
                key.push(0xFF);
                key.extend_from_slice(id.as_bytes());
                let _ = idx_source.remove(key);

                if let Some(cid) = event.metadata.correlation_id {
                    let idx_corr = self.tree_idx_corr()?;
                    let mut key = Vec::new();
                    key.extend_from_slice(cid.as_bytes());
                    key.extend_from_slice(id.as_bytes());
                    let _ = idx_corr.remove(key);
                }
            }
        }
        Ok(events.remove(id.as_bytes())?.map(|ivec| ivec.to_vec()))
    }

    // ACK com deserialização
    pub fn ack_event(&self, id: Uuid) -> Result<Option<Event>> {
        match self.ack(id)? {
            Some(data) => {
                let event = serde_json::from_slice(&data)?;
                Ok(Some(event))
            }
            None => Ok(None),
        }
    }

    /// Leitura não-destrutiva de um evento pelo ID
    pub fn read_event(&self, id: Uuid) -> Result<Option<Event>> {
        let events = self.tree_events()?;
        match events.get(id.as_bytes())? {
            Some(ivec) => {
                let event: Event = serde_json::from_slice(&ivec)?;
                Ok(Some(event))
            }
            None => Ok(None),
        }
    }

    // Estatísticas do store
    pub fn stats(&self) -> Result<StoreStats> {
        let total_events = self.tree_events()?.len();

        Ok(StoreStats {
            total_events,
            tree_stats: None, // TreeStats não está disponível na versão atual do sled
        })
    }

    // Busca por metadata
    pub fn find_by_source(&self, source: &str) -> Result<Vec<(Uuid, Event)>> {
        let mut results = Vec::new();

        let idx = self.tree_idx_source()?;
        let prefix = {
            let mut p = Vec::new();
            p.extend_from_slice(source.as_bytes());
            p.push(0xFF);
            p
        };
        for item in idx.scan_prefix(prefix) {
            let (key, _) = item?;
            if key.len() >= 1 + 16 {
                let id_bytes = &key[key.len()-16..];
                let id = Uuid::from_slice(id_bytes).map_err(|e| sled::Error::Unsupported(e.to_string()))?;
                if let Some(event) = self.read_event(id)? {
                    results.push((id, event));
                }
            }
        }

        Ok(results)
    }

    // Busca por correlation_id
    pub fn find_by_correlation_id(&self, correlation_id: Uuid) -> Result<Vec<(Uuid, Event)>> {
        let mut results = Vec::new();

        let idx = self.tree_idx_corr()?;
        let mut prefix = Vec::new();
        prefix.extend_from_slice(correlation_id.as_bytes());
        for item in idx.scan_prefix(prefix) {
            let (key, _) = item?;
            if key.len() >= 16 + 16 {
                let id_bytes = &key[16..32];
                let id = Uuid::from_slice(id_bytes).map_err(|e| sled::Error::Unsupported(e.to_string()))?;
                if let Some(event) = self.read_event(id)? {
                    results.push((id, event));
                }
            }
        }

        Ok(results)
    }
}

#[derive(Debug)]
pub struct StoreStats {
    pub total_events: usize,
    pub tree_stats: Option<String>, // TreeStats não está disponível na versão atual do sled
}

// Store com cache para melhor performance
pub struct CachedStore {
    store: DurableStore,
    cache: Arc<RwLock<HashMap<Uuid, Event>>>,
}

impl CachedStore {
    pub fn new(store: DurableStore) -> Self {
        Self {
            store,
            cache: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn persist_event(&self, event: &Event) -> Result<Uuid> {
        let id = self.store.persist_event(event).await?;

        // Adicionar ao cache
        let mut cache = self.cache.write().await;
        cache.insert(id, event.clone());

        Ok(id)
    }

    pub async fn get_event(&self, id: Uuid) -> Result<Option<Event>> {
        // Tentar cache primeiro
        {
            let cache = self.cache.read().await;
            if let Some(event) = cache.get(&id) {
                return Ok(Some(event.clone()));
            }
        }

        // Se não estiver no cache, ler no store (não-destrutivo)
        if let Some(event) = self.store.read_event(id)? {
            // Adicionar ao cache
            let mut cache = self.cache.write().await;
            cache.insert(id, event.clone());
            Ok(Some(event))
        } else {
            Ok(None)
        }
    }
}
