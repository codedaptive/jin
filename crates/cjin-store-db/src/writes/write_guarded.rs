use ccsrv_db::DbError;
use crate::Database;
use ccsrv_db::persistence_kit::RowStore;
use std::time::Instant;

impl Database {
    pub(crate) fn write_guarded<T>(
        &self, call: &str, guard: fn(&Self) -> Result<(), String>,
        block: impl FnOnce(&dyn RowStore) -> Result<T, DbError>,
    ) -> Result<T, DbError> {
        self.admit_write(call, guard)?;
        let since = Instant::now();
        let result = self.0.write(block).map_err(|e| DbError::Backend(self.write_failure(call, e)));
        self.saved(call, since);
        result
    }
}
