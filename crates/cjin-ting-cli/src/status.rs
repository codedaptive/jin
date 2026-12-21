use crate::CliTing;
use cjin_ting::NotReady;
use std::time::{Duration, Instant};

pub const READY_BOUND: Duration = Duration::from_secs(10);

impl CliTing {
    pub(crate) fn status(&self, cap: Option<Instant>) -> Result<(), NotReady> {
        self.status_read(cap).0
    }
}
