use super::MissingStore;
use std::sync::PoisonError;
use std::time::Instant;

impl MissingStore<'_> {
    pub fn latest_listing_end(&self) -> Option<Instant> {
        *self.listing_end.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
