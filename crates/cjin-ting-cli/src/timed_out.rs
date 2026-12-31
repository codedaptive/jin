use crate::{bound_cut::bound_cut, cut_answer::CutAnswer, round_up_secs::round_up_secs, CliTing};
use cjin_ting::{NotReady, NotYetWhy, TingError};
use std::time::{Duration, Instant};

impl CliTing {
    pub(crate) fn timed_out(&self, until: Option<Instant>, waited: Duration) -> TingError {
        if bound_cut(self.deadline, until) {
            TingError::cut()
        } else if waited.is_zero() {
            TingError::NotReady(NotReady::NotAsked)
        } else {
            TingError::NotYet { folder: self.top.clone(), why: NotYetWhy::Silent(round_up_secs(waited)) }
        }
    }
}
