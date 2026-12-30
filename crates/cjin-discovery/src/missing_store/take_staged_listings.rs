use super::MissingStore;
use std::sync::PoisonError;

impl MissingStore<'_> {
    pub fn take_staged_listings(&self) -> Vec<(String, String)> {
        std::mem::take(&mut *self.staged.lock().unwrap_or_else(PoisonError::into_inner))
    }
}
