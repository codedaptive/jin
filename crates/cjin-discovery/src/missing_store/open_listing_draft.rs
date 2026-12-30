use super::MissingStore;
use crate::listing_attempt::ListingAttempt;
use cjin_rows::Row;
use cjin_runner::BuildRecords;
use std::sync::PoisonError;
use std::time::{Instant, SystemTime};

impl MissingStore<'_> {
    pub(crate) fn open_listing_draft(
        &self, source: &str, started: (SystemTime, Instant), (ended_monotonic, ended_at): (Instant, SystemTime),
        listed: &[Row], builds: impl FnOnce() -> BuildRecords,
    ) {
        if self.settlement.is_none() {
            return;
        }
        let builds = builds();
        let reads = listed.iter().chain(builds.reads.iter().flat_map(|(_, _, rows)| rows)).cloned().collect();
        let attempt = ListingAttempt { started, ended_at, ended_monotonic, reads, builds, inventory: None };
        self.drafts.lock().unwrap_or_else(PoisonError::into_inner).insert(source.to_owned(), attempt);
    }
}
