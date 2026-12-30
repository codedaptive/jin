use super::MissingStore;
use crate::listing_attempt::ListingAttempt;
use crate::StagedListing;
use cjin_store::{UnsettledBuildReads, UnsettledBuildWrites, UnsettledListing, UnsettledListingNote};
use std::sync::PoisonError;

impl MissingStore<'_> {
    pub(crate) fn save_listing_unsettled(
        &self, source: &str, attempt: &ListingAttempt, note: UnsettledListingNote<'_>,
    ) -> Result<(), String> {
        let Some(settlement) = self.settlement else { return Ok(()) };
        let inventory = attempt.inventory.as_ref();
        let builds = inventory.map(|_| &attempt.builds);
        let build_reads: Vec<_> = builds.into_iter().flat_map(|builds| &builds.reads)
            .map(|(unit, artifact, rows)| UnsettledBuildReads { unit, artifact, rows })
            .collect();
        let build_writes: Vec<_> = builds.into_iter().flat_map(|builds| &builds.writes)
            .map(|(unit, files)| UnsettledBuildWrites { unit, files })
            .collect();
        let listing = UnsettledListing {
            source,
            key: inventory.map_or("", |inventory| inventory.key.as_str()),
            rows: inventory.map_or(&[][..], |inventory| inventory.rows.as_slice()),
            ended_at: attempt.ended_at,
            ended_monotonic: attempt.ended_monotonic,
            outcome: inventory.map(|inventory| inventory.outcome.as_unsettled()),
            note: Some(note),
            build_reads: &build_reads, build_writes: &build_writes,
        };
        let id = self.guarded_write(None, || self.timed(|| settlement.save_listing_unsettled(listing).map(Some)))?;
        self.staged.lock().unwrap_or_else(PoisonError::into_inner).extend(id.map(|id| StagedListing {
            id, source: source.to_owned(), started: attempt.started, reads: attempt.reads.clone(),
            evidence: attempt.evidence.clone(), unwatched_link: attempt.unwatched_link.clone(),
        }));
        Ok(())
    }
}
