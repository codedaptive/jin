use super::call_written::call_written;
use super::{Database, DbError};
use ccsrv_db::persistence_kit::RowStore;
use cjin_store::Held;
use std::time::Instant;

impl Database {
    pub(super) fn write<T>(
        &self, call: &str, block: impl FnOnce(&dyn RowStore) -> Result<T, DbError>,
    ) -> Result<T, DbError> {
        self.write_holding(call, Self::marked, |store| Ok((block(store)?, Some(Held::default()))))
    }

    pub(super) fn write_holding<T>(
        &self, call: &str, guard: fn(&Self) -> Result<(), String>,
        block: impl FnOnce(&dyn RowStore) -> Result<(T, Option<Held>), DbError>,
    ) -> Result<T, DbError> {
        let mut state = self.call_state();
        let (out, next) = self.write_guarded(call, guard, |store| {
            let (out, held) = block(store)?;
            Ok((out, held.map(|held| call_written(store, &state, &held)).transpose()?))
        })?;
        if let Some(next) = next {
            *state = next;
        }
        Ok(out)
    }

    pub(super) fn read_for_save<T>(
        &self, call: &str, block: impl FnOnce(&dyn RowStore) -> Result<T, DbError>,
    ) -> Result<T, DbError> {
        self.admit_write(call, Self::marked)?;
        self.0.read(block).map_err(|e| DbError::Backend(self.failure(call, e)))
    }

    pub(super) fn saved(&self, call: &str, since: Instant) {
        if let Err(overrun) = self.deadline().check_save(call, since, Instant::now()) {
            self.3.mark(overrun);
        }
    }
}
