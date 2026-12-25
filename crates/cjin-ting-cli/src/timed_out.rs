use crate::{bound_cut::bound_cut, round_up_secs::round_up_secs, CliTing};
use cjin_ting::{NotReady, NotYetWhy, TingError};
use std::time::{Duration, Instant};

impl CliTing {
    pub(crate) fn timed_out(&self, until: Option<Instant>, waited: Duration) -> TingError {
        if bound_cut(self.deadline, until) {
            TingError::NotReady(NotReady::StoppedAtBound)
        } else {
            TingError::NotYet { folder: self.top.clone(), why: NotYetWhy::Silent(round_up_secs(waited)) }
        }
    }
}
