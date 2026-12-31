use ccsrv_db::DbError;
use crate::Database;

impl Database {
    pub(super) fn admit_write(
        &self, call: &str, guard: fn(&Self) -> Result<(), String>,
    ) -> Result<(), DbError> {
        self.refuse_read_only(call).map_err(DbError::Backend)?;
        guard(self).map_err(DbError::Backend)
    }
}
