use super::Database;
use cjin_store::CallState;
use std::sync::MutexGuard;

impl Database {
    pub(super) fn call_state(&self) -> MutexGuard<'_, CallState> {
        self.6.lock().unwrap_or_else(|e| e.into_inner())
    }
}
