use super::{Database, DbError};
use ccsrv_db::persistence_kit::RowStore;

impl Database {
    pub(super) fn write_unbounded<T>(
        &self, call: &str, guard: fn(&Self) -> Result<(), String>,
        block: impl FnOnce(&dyn RowStore) -> Result<T, DbError>,
    ) -> Result<T, DbError> {
        self.refuse_read_only(call).map_err(DbError::Backend)?;
        guard(self).map_err(DbError::Backend)?;
        self.0.write(block).map_err(|e| DbError::Backend(self.failure(call, e)))
    }
}
