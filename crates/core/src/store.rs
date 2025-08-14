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
        let serialized = serde_json::to_vec(event)?;
        self.persist_async(&serialized).await
    }

    // Batching para performance
    pub async fn persist_batch(&self, events: Vec<Event>) -> Result<Vec<Uuid>> {
        let mut ids = Vec::with_capacity(events.len());

        for event in events {
            let id = Uuid::new_v4();
            let serialized = serde_json::to_vec(&event)?;
            self.db.insert(id.as_bytes(), serialized)?;
            ids.push(id);
        }

        self.db.flush_async().await?;
        Ok(ids)
    }

    pub fn replay(&self) -> impl Iterator<Item = sled::Result<(Uuid, Vec<u8>)>> + '_ {
        self.db.iter().filter_map(|res| match res {
            Ok((k, v)) => match Uuid::from_slice(&k) {
                Ok(id) => Some(Ok((id, v.to_vec()))),
                Err(_) => None, // ignora entradas inválidas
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
        Ok(self.db.remove(id.as_bytes())?.map(|ivec| ivec.to_vec()))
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
        match self.db.get(id.as_bytes())? {
            Some(ivec) => {
                let event: Event = serde_json::from_slice(&ivec)?;
                Ok(Some(event))
            }
            None => Ok(None),
        }
    }

    // Estatísticas do store
    pub fn stats(&self) -> Result<StoreStats> {
        let total_events = self.db.len();
        
        Ok(StoreStats {
            total_events,
            tree_stats: None, // TreeStats não está disponível na versão atual do sled
        })
    }

    // Busca por metadata
    pub fn find_by_source(&self, source: &str) -> Result<Vec<(Uuid, Event)>> {
        let mut results = Vec::new();
        
        for res in self.replay() {
            let (id, data) = res.map_err(StoreError::from)?;
            // Tentar deserializar como Event primeiro
            if let Ok(event) = serde_json::from_slice::<Event>(&data) {
                if event.metadata.source == source {
                    results.push((id, event));
                }
            }
        }
        
        Ok(results)
    }

    // Busca por correlation_id
    pub fn find_by_correlation_id(&self, correlation_id: Uuid) -> Result<Vec<(Uuid, Event)>> {
        let mut results = Vec::new();
        
        for res in self.replay() {
            let (id, data) = res.map_err(StoreError::from)?;
            // Tentar deserializar como Event primeiro
            if let Ok(event) = serde_json::from_slice::<Event>(&data) {
                if event.metadata.correlation_id == Some(correlation_id) {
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
