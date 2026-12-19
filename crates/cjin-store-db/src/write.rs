use super::{Database, DbError};
use ccsrv_db::persistence_kit::RowStore;
use std::time::Instant;

impl Database {
    pub(super) fn write<T>(
        &self, call: &str, block: impl FnOnce(&dyn RowStore) -> Result<T, DbError>,
    ) -> Result<T, DbError> {
        self.marked().map_err(DbError::Backend)?;
        let since = Instant::now();
        let result = self.0.write(block).map_err(|e| DbError::Backend(self.failure(call, e)));
        self.saved(call, since);
        result
    }

    pub(super) fn read_for_save<T>(
        &self, call: &str, block: impl FnOnce(&dyn RowStore) -> Result<T, DbError>,
    ) -> Result<T, DbError> {
        self.marked().map_err(DbError::Backend)?;
        self.0.read(block).map_err(|e| DbError::Backend(self.failure(call, e)))
    }

    pub(super) fn saved(&self, call: &str, since: Instant) {
        if let Err(overrun) = self.deadline().check_save(call, since) {
            self.3.get_or_init(|| overrun);
        }
    }
}
