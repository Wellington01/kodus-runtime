use sled::{Db, IVec};
use uuid::Uuid;

pub struct DurableStore {
    db: Db,
}

impl DurableStore {
    pub fn open(path: &str) -> sled::Result<Self> {
        let db = sled::open(path)?;
        Ok(Self { db })
    }

    pub fn persist(&self, payload: &[u8]) -> sled::Result<Uuid> {
        let id = Uuid::new_v4();
        self.db.insert(id.as_bytes(), payload)?;
        // flush_async não bloqueia o executor async
        self.db.flush_async()?;
        Ok(id)
    }

    pub fn ack(&self, id: Uuid) -> sled::Result<Option<IVec>> {
        self.db.remove(id.as_bytes())
    }
}