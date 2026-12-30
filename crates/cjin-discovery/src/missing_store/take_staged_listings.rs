use super::MissingStore;
use crate::StagedListing;
use std::sync::PoisonError;

impl MissingStore<'_> {
    pub fn take_staged_listings(&self) -> Vec<StagedListing> {
        std::mem::take(&mut *self.staged.lock().unwrap_or_else(PoisonError::into_inner))
    }
}
