use super::{latch::Kind, Latch, Unusable};
use std::sync::MutexGuard;

impl Latch {
    pub(super) fn lock(&self) -> MutexGuard<'_, Option<(Unusable, Kind)>> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }
}
