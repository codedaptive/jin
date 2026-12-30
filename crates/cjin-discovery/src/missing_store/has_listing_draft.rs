use super::MissingStore;
use std::sync::PoisonError;

impl MissingStore<'_> {
    pub fn has_listing_draft(&self, source: &str) -> bool {
        self.drafts.lock().unwrap_or_else(PoisonError::into_inner).contains_key(source)
    }
}
