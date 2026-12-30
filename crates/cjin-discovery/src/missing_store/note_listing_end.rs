use super::MissingStore;
use std::sync::PoisonError;
use std::time::Instant;

impl MissingStore<'_> {
    pub(crate) fn note_listing_end(&self) {
        *self.listing_end.lock().unwrap_or_else(PoisonError::into_inner) = Some(Instant::now());
    }
}
