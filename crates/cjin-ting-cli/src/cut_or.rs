use crate::{cut_answer::CutAnswer, first_stop::first_stop, CliTing};
use cjin_ting::StopKind;
use std::time::Instant;

impl CliTing {
    pub(crate) fn cut_or<E: CutAnswer>(&self, own_end: Option<Instant>, state: E) -> E {
        match first_stop(cjin_runner::stop_requested_at(), self.deadline, own_end) {
            Some(StopKind::Told) => E::told(),
            Some(StopKind::Bound) => E::cut(),
            None => state,
        }
    }
}
