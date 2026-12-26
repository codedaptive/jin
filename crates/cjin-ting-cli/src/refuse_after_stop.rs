use crate::{stop_first::stop_first, told_to_stop::told_to_stop, CliTing};
use cjin_ting::TingError;
use std::time::{Duration, Instant};

impl CliTing {
    pub(crate) fn refuse_after_stop(&self, args: &[&str], until: Option<Instant>) -> Result<(), TingError> {
        if !cjin_runner::stop_requested() {
            return Ok(());
        }
        if stop_first(cjin_runner::stop_requested_at(), self.deadline, until) {
            Err(told_to_stop(args))
        } else {
            Err(self.timed_out(until, Duration::ZERO))
        }
    }
}
