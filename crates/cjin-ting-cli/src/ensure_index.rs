use crate::CliTing;
use cjin_ting::TingError;
use std::process::Child;
use std::sync::atomic::Ordering::{AcqRel, Acquire, Release};
use std::time::Instant;

impl CliTing {
    pub(crate) fn ensure_index(&self, slot: &mut Option<(Child, cjin_runner::Family)>) -> Result<bool, TingError> {
        if self.indexed.compare_exchange(false, true, AcqRel, Acquire).is_err() {
            return Ok(false);
        }
        let at = Instant::now();
        let started = crate::fill_slot::fill_slot(slot, || self.start_verb("index"));
        if matches!(started, Ok(true)) {
            self.catch_up_asked(at);
        } else {
            self.indexed.store(false, Release);
        }
        started
    }
}
