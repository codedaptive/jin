use crate::CliTing;
use std::sync::PoisonError;

impl CliTing {
    pub(crate) fn work_shown(&self) {
        let mut clock = self.idle.lock().unwrap_or_else(PoisonError::into_inner);
        clock.work_seen |= clock.asked.is_some();
    }
}
