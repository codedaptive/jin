use super::MissingStore;
use std::sync::PoisonError;

impl MissingStore<'_> {
    pub fn saved_listings(&self) -> Vec<String> {
        self.saved.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }
}
