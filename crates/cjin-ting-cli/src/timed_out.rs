use crate::{round_up_secs::round_up_secs, CliTing};
use cjin_ting::{NotYetWhy, TingError};
use std::time::{Duration, Instant};

impl CliTing {
    pub(crate) fn timed_out(&self, until: Option<Instant>, waited: Duration) -> TingError {
        self.cut_or(until, TingError::NotYet { folder: self.top.clone(), why: NotYetWhy::Silent(round_up_secs(waited)) })
    }
}
