use crate::calls::call_written::call_written;
use super::counting_store::CountingStore;
use crate::calls::unmet::Unmet;
use ccsrv_db::DbError;
use crate::Database;
use ccsrv_db::persistence_kit::RowStore;
use cjin_store::Held;
use std::sync::atomic::AtomicUsize;
use std::time::Instant;

impl Database {
    pub(crate) fn write<T>(
        &self, call: &str, block: impl FnOnce(&dyn RowStore) -> Result<T, DbError>,
    ) -> Result<T, DbError> {
        self.write_holding(call, Self::marked, |store, _| Ok((block(store)?, Some(Held::default()))))
    }

    pub(crate) fn write_holding<T>(
        &self, call: &str, guard: fn(&Self) -> Result<(), String>,
        block: impl FnOnce(&dyn RowStore, &mut Vec<Unmet>) -> Result<(T, Option<Held>), DbError>,
    ) -> Result<T, DbError> {
        let mut state = self.call_state();
        let mut unread = vec![];
        let written = self.write_guarded(call, guard, |store| {
            let mut counting = CountingStore { store, changed: AtomicUsize::new(0) };
            let (out, held) = block(&counting, &mut unread)?;
            let changed = *counting.changed.get_mut() > 0;
            let next = held.map(|held| {
                call_written(store, &state, &held, changed || held != Held::default(), &mut unread)
            }).transpose()?;
            Ok((out, next))
        });
        self.meet(unread);
        let (out, next) = written?;
        if let Some(next) = next {
            *state = next;
        }
        Ok(out)
    }

    pub(super) fn read_for_save<T>(
        &self, call: &str, again: Option<Instant>, block: impl FnOnce(&dyn RowStore) -> Result<T, DbError>,
    ) -> Result<T, DbError> {
        self.admit_write(call, Self::marked)?;
        if let Some(since) = again {
            self.deadline().check_save(call, since, Instant::now())
                .map_err(|overrun| DbError::Backend(self.3.mark(overrun).to_string()))?;
        }
        self.0.read(block).map_err(|e| DbError::Backend(self.failure(call, e)))
    }

    pub(super) fn saved(&self, call: &str, since: Instant) {
        if let Err(overrun) = self.deadline().check_save(call, since, Instant::now()) {
            self.3.mark(overrun);
        }
    }
}

#[cfg(test)]
#[path = "read_for_save_tests.rs"]
mod read_for_save_tests;
