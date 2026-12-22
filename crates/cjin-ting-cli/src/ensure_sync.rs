use crate::CliTing;
use cjin_ting::TingError;
use std::process::Child;
use std::sync::atomic::Ordering::{AcqRel, Acquire, Release};

impl CliTing {
    pub(crate) fn ensure_sync(&self, sync: &mut Option<(Child, cjin_runner::Family)>) -> Result<(), TingError> {
        if self.synced.compare_exchange(false, true, AcqRel, Acquire).is_err() {
            return Ok(());
        }
        let started = crate::fill_slot::fill_slot(sync, || self.start_verb("sync"));
        if !matches!(started, Ok(true)) {
            self.synced.store(false, Release);
        }
        started.map(|_| ())
    }
}
