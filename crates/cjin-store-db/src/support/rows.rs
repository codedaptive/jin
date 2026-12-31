use super::set_cache::SetCache;
use crate::Database;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::DbError;
use cjin_store::SharedRows;

impl SetCache {
    pub(super) fn rows(&mut self, db: &Database, store: &dyn RowStore, digest: &str) -> Result<Option<SharedRows>, DbError> {
        if let Some(rows) = self.sets.get(digest) {
            return Ok(rows.clone());
        }
        let mut unread = Vec::new();
        let rows = self.load(store, digest, None, &mut unread);
        if !unread.is_empty() { db.meet(unread); }
        let rows = rows?;
        self.sets.insert(digest.to_string(), rows.clone());
        Ok(rows)
    }
}
