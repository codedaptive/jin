use crate::queued_receipt::QueuedReceipt;
use cjin_cases::TestCase;
use cjin_discovery::StagedListing;
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

mod at_bound;
mod capture;

#[derive(Default)]
pub(crate) struct WatchWork {
    pub receipts: Vec<QueuedReceipt>,
    pub listings: Vec<StagedListing>,
    pub listings_saved: usize,
    pub told: bool,
    pub closed: bool,
    pub cut: Option<Instant>,
    pub placement: Option<cjin_runner::RunFault>,
    pub placement_build: Option<String>,
    pub cases: BTreeMap<String, Vec<TestCase>>,
    pub dependent_nodes: BTreeMap<String, BTreeSet<String>>,
    pub start_refused: Option<String>,
}
