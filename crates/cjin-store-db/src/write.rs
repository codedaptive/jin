use super::{Database, DbError};
use ccsrv_db::persistence_kit::RowStore;
use std::time::Instant;

impl Database {
    pub(super) fn write<T>(
        &self, call: &str, block: impl FnOnce(&dyn RowStore) -> Result<T, DbError>,
    ) -> Result<T, DbError> {
        self.write_guarded(call, Self::marked, block)
    }

    pub(super) fn read_for_save<T>(
        &self, call: &str, block: impl FnOnce(&dyn RowStore) -> Result<T, DbError>,
    ) -> Result<T, DbError> {
        self.refuse_read_only(call).map_err(DbError::Backend)?;
        self.marked().map_err(DbError::Backend)?;
        self.0.read(block).map_err(|e| DbError::Backend(self.failure(call, e)))
    }

    pub(super) fn saved(&self, call: &str, since: Instant) {
        if let Err(overrun) = self.deadline().check_save(call, since) {
            self.3.mark(overrun);
        }
    }
}
