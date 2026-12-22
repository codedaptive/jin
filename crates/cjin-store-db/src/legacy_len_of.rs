use super::legacy_len::LegacyLen;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::DbError;

impl LegacyLen {
    pub(super) fn of(&mut self, store: &dyn RowStore) -> Result<usize, DbError> {
        Ok(self.rows(store)?.len())
    }
}

#[cfg(test)]
#[path = "legacy_len_of_tests.rs"]
mod tests;
