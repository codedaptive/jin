use crate::run_end_ms::run_end_ms;
use crate::{PendingBuilds, StoredInventory, UnsettledListing, UnsettledListingOutcome};

pub struct PendingListing {
    pub builds: PendingBuilds,
    pub source: String,
    pub inventory: StoredInventory,
    pub ended_ms: i64,
    pub id: String,
}

impl PendingListing {
    pub(crate) fn of(listing: UnsettledListing<'_>, id: String) -> PendingListing {
        let mut inventory = StoredInventory {
            key: listing.key.into(),
            rows: listing.rows.to_vec(),
            tests: Vec::new(),
            ignored: Vec::new(),
            needs_features: None,
            failure: None,
            test_files: Vec::new(),
        };
        match listing.outcome {
            UnsettledListingOutcome::Listed { tests, ignored, needs_features, test_files } => {
                inventory.tests = tests.to_vec();
                inventory.ignored = ignored.to_vec();
                inventory.needs_features = needs_features.cloned();
                inventory.test_files = test_files.to_vec();
            }
            UnsettledListingOutcome::Failed { failure } => inventory.failure = Some(failure.into()),
        }
        let builds = PendingBuilds::of(listing.ended_at, listing.build_reads, listing.build_writes);
        PendingListing { builds, source: listing.source.into(), inventory, ended_ms: run_end_ms(listing.ended_at), id }
    }
}

#[cfg(test)]
#[path = "pending_listing_tests.rs"]
mod tests;
