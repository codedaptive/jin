use crate::run_end_ms::run_end_ms;
use crate::{Finding, PendingBuilds, StoredInventory, UnsettledListing, UnsettledListingOutcome, LISTING_NOTE_KIND};
use cjin_rows::Row;

pub struct PendingListing {
    pub builds: PendingBuilds,
    pub source: String,
    pub inventory: Option<StoredInventory>,
    pub ended_ms: i64,
    pub id: String,
    note: Option<(Vec<String>, String)>,
}

impl PendingListing {
    pub(crate) fn of(listing: UnsettledListing<'_>, id: String) -> PendingListing {
        let inventory = listing.outcome.map(|outcome| inventory_of(listing.key, listing.rows, outcome));
        let note = listing.note.map(|note| (note.identity.to_vec(), note.message.into()));
        let builds = PendingBuilds::of(listing.ended_at, listing.build_reads, listing.build_writes);
        let ended_ms = run_end_ms(listing.ended_at);
        PendingListing { builds, source: listing.source.into(), inventory, ended_ms, id, note }
    }

    pub fn note_finding(&self) -> Option<Finding<'_>> {
        self.note.as_ref().map(|(tests, message)| Finding::Feedback {
            kind: LISTING_NOTE_KIND,
            tests,
            message: message.clone(),
        })
    }
}

fn inventory_of(key: &str, rows: &[Row], outcome: UnsettledListingOutcome<'_>) -> StoredInventory {
    let mut inventory = StoredInventory {
        key: key.into(),
        rows: rows.to_vec(),
        tests: Vec::new(),
        ignored: Vec::new(),
        needs_features: None,
        failure: None,
        test_files: Vec::new(),
    };
    match outcome {
        UnsettledListingOutcome::Listed { tests, ignored, needs_features, test_files } => {
            inventory.tests = tests.to_vec();
            inventory.ignored = ignored.to_vec();
            inventory.needs_features = needs_features.cloned();
            inventory.test_files = test_files.to_vec();
        }
        UnsettledListingOutcome::Failed { failure } => inventory.failure = Some(failure.into()),
    }
    inventory
}

#[cfg(test)]
#[path = "pending_listing_tests.rs"]
mod tests;
