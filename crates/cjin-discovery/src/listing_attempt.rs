use crate::draft_inventory::DraftInventory;
use cjin_runner::BuildRecords;
use std::time::{Instant, SystemTime};

pub(crate) struct ListingAttempt {
    pub(crate) ended_at: SystemTime,
    pub(crate) ended_monotonic: Instant,
    pub(crate) builds: BuildRecords,
    pub(crate) inventory: Option<DraftInventory>,
}
