use crate::draft_inventory::DraftInventory;
use cjin_rows::{Row, RunEvidence};
use cjin_runner::BuildRecords;
use std::time::{Instant, SystemTime};

pub(crate) struct ListingAttempt {
    pub(crate) started: (SystemTime, Instant),
    pub(crate) ended_at: SystemTime,
    pub(crate) ended_monotonic: Instant,
    pub(crate) reads: Vec<Row>,
    pub(crate) evidence: RunEvidence,
    pub(crate) unwatched_link: Option<String>,
    pub(crate) builds: BuildRecords,
    pub(crate) inventory: Option<DraftInventory>,
}
