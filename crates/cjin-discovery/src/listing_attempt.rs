use cjin_runner::BuildRecords;
use std::time::SystemTime;

pub(crate) struct ListingAttempt {
    pub(crate) ended_at: SystemTime,
    pub(crate) builds: BuildRecords,
}
