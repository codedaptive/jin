use super::budgeted::Budgeted;
use crate::Database;
use ccsrv_db::DbError;
use ccsrv_db::persistence_kit::RowStore;
use std::time::Instant;

impl Database {
    pub(crate) fn read<T>(
        &self, call: &str, block: impl FnOnce(&dyn RowStore) -> Result<T, DbError>,
    ) -> Result<T, DbError> {
        let since = Instant::now();
        self.check(call, since).map_err(DbError::Backend)?;
        let deadline = self.deadline();
        let missed = std::sync::OnceLock::new();
        let result = self.0.read(|store| block(&Budgeted { store, deadline, call, since, missed: &missed }));
        deadline.spend(since, Instant::now());
        result.map_err(|e| DbError::Backend(match missed.into_inner() {
            Some(miss) => self.3.mark_budget(miss).to_string(),
            None => self.failure(call, e),
        }))
    }
}
