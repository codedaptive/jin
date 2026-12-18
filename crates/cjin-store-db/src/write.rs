use super::{Database, DbError};
use ccsrv_db::persistence_kit::RowStore;
use std::time::Instant;

impl Database {
    pub(super) fn write<T>(
        &self, call: &str, block: impl FnOnce(&dyn RowStore) -> Result<T, DbError>,
    ) -> Result<T, DbError> {
        self.check(call, Instant::now()).map_err(DbError::Backend)?;
        self.0.write(block).map_err(|e| DbError::Backend(self.failure(call, e)))
    }
}
