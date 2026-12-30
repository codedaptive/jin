use super::MissingStore;
use cjin_rows::Row;
use cjin_runner::BuildRecords;
use cjin_store::{UnsettledBuildReads, UnsettledBuildWrites, UnsettledListing, UnsettledListingOutcome};
use std::sync::PoisonError;
use std::time::SystemTime;

impl MissingStore<'_> {
    pub(crate) fn save_listing_unsettled(
        &self, source: &str, key: &str, rows: &[Row], outcome: UnsettledListingOutcome<'_>, ended_at: SystemTime,
        builds: &BuildRecords,
    ) -> Result<(), String> {
        let Some(settlement) = self.settlement else { return Ok(()) };
        let build_reads: Vec<_> = builds.reads.iter()
            .map(|(unit, artifact, rows)| UnsettledBuildReads { unit, artifact, rows })
            .collect();
        let build_writes: Vec<_> = builds.writes.iter()
            .map(|(unit, files)| UnsettledBuildWrites { unit, files })
            .collect();
        let listing = UnsettledListing {
            source, key, rows, ended_at, outcome: Some(outcome), note: None,
            build_reads: &build_reads, build_writes: &build_writes,
        };
        let id = self.guarded_write(None, || self.timed(|| settlement.save_listing_unsettled(listing).map(Some)))?;
        self.staged.lock().unwrap_or_else(PoisonError::into_inner).extend(id);
        Ok(())
    }
}
