use super::MissingStore;
use crate::listing_attempt::ListingAttempt;
use std::sync::PoisonError;

impl MissingStore<'_> {
    pub(crate) fn take_listing_draft(&self, source: &str) -> Option<ListingAttempt> {
        self.drafts.lock().unwrap_or_else(PoisonError::into_inner).remove(source)
    }
}
