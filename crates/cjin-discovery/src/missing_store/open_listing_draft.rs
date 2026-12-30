use super::MissingStore;
use crate::listing_attempt::ListingAttempt;
use cjin_rows::{Row, RunEvidence, LIST};
use cjin_runner::BuildRecords;
use std::sync::PoisonError;
use std::time::{Instant, SystemTime};

impl MissingStore<'_> {
    pub(crate) fn open_listing_draft(
        &self, source: &str, started: (SystemTime, Instant), (ended_monotonic, ended_at): (Instant, SystemTime),
        folders: Vec<Row>, (listed, evidence): (&[Row], RunEvidence), builds: impl FnOnce() -> BuildRecords,
    ) {
        if self.settlement.is_none() {
            return;
        }
        let builds = builds();
        let before: std::collections::HashSet<_> = folders.iter().map(|row| row.name.as_str()).collect();
        let mut reads: Vec<_> = listed.iter().chain(builds.reads.iter().flat_map(|(_, _, rows)| rows))
            .filter(|row| row.kind != LIST || !before.contains(row.name.as_str())).cloned().collect();
        reads.extend(folders);
        let attempt = ListingAttempt { started, ended_at, ended_monotonic, reads, evidence, builds, inventory: None };
        self.drafts.lock().unwrap_or_else(PoisonError::into_inner).insert(source.to_owned(), attempt);
    }
}
