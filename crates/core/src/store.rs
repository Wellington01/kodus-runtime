use sled::Db;
use uuid::Uuid;

pub struct DurableStore {
    db: Db,
}

impl DurableStore {
    pub fn open(path: &str) -> sled::Result<Self> {
        Ok(Self {
            db: sled::open(path)?,
        })
    }

    pub fn persist(&self, payload: &[u8]) -> sled::Result<Uuid> {
        let id = Uuid::new_v4();
        self.db.insert(id.as_bytes(), payload)?;
        self.db.flush()?; // síncrono; async = flush_async().await
        Ok(id)
    }

    pub fn replay(&self) -> impl Iterator<Item = sled::Result<(Uuid, Vec<u8>)>> + '_ {
        self.db
            .iter()
            .map(|res| res.map(|(k, v)| (Uuid::from_slice(&k).unwrap(), v.to_vec())))
    }

    pub fn ack(&self, id: Uuid) -> sled::Result<Option<Vec<u8>>> {
        // remove devolve o payload antigo; assim o teste confere is_some()
        Ok(self.db.remove(id.as_bytes())?.map(|ivec| ivec.to_vec()))
    }
}
