use super::legacy_len::LegacyLen;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::DbError;
use cjin_rows::Row;

impl LegacyLen {
    pub(super) fn rows(&mut self, store: &dyn RowStore) -> Result<&[Row], DbError> {
        match &mut self.0 {
            Some(rows) => Ok(rows),
            slot @ None => Ok(slot.insert(super::legacy_rows::legacy_rows(store)?)),
        }
    }
}

#[cfg(test)]
#[path = "legacy_len_rows_tests.rs"]
mod tests;
