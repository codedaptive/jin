use super::{budgeted::Budgeted, Database, DbError};
use ccsrv_db::persistence_kit::RowStore;
use std::time::Instant;

impl Database {
    pub(super) fn read<T>(
        &self, call: &str, block: impl FnOnce(&dyn RowStore) -> Result<T, DbError>,
    ) -> Result<T, DbError> {
        let since = Instant::now();
        self.check(call, since).map_err(DbError::Backend)?;
        let deadline = self.deadline();
        let result = self.0.read(|store| block(&Budgeted { store, deadline, call, since }));
        deadline.spend(since);
        result.map_err(|e| DbError::Backend(self.failure(call, e)))
    }
}
