use ccsrv_db::DbError;
use crate::Database;
use ccsrv_db::persistence_kit::RowStore;

impl Database {
    pub(crate) fn write_unbounded<T>(
        &self, call: &str, guard: fn(&Self) -> Result<(), String>,
        block: impl FnOnce(&dyn RowStore) -> Result<T, DbError>,
    ) -> Result<T, DbError> {
        self.admit_write(call, guard)?;
        self.0.write(block).map_err(|e| DbError::Backend(self.failure(call, e)))
    }
}
