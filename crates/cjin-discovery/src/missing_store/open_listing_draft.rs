use super::MissingStore;
use crate::listing_attempt::ListingAttempt;
use cjin_runner::BuildRecords;
use std::sync::PoisonError;
use std::time::SystemTime;

impl MissingStore<'_> {
    pub(crate) fn open_listing_draft(&self, source: &str, builds: impl FnOnce() -> BuildRecords) {
        if self.settlement.is_none() {
            return;
        }
        let ended_at = SystemTime::now();
        let attempt = ListingAttempt { ended_at, builds: builds(), inventory: None };
        self.drafts.lock().unwrap_or_else(PoisonError::into_inner).insert(source.to_owned(), attempt);
    }
}
