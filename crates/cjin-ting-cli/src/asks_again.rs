use crate::{idle_pause::idle_pause, status_gap::StatusGap, CliTing};
use cjin_ting::NotReady;
use std::sync::PoisonError;
use std::time::Instant;

impl CliTing {
    pub(crate) fn asks_again(&self, state: &NotReady, gap: StatusGap, end: Instant) -> bool {
        match (state, gap) {
            (NotReady::NotYet(_), StatusGap::Read) => {
                self.work_shown();
                true
            }
            (NotReady::NotYet(_), _) | (NotReady::Incomplete(_), StatusGap::Late | StatusGap::UnknownState) => true,
            (NotReady::Incomplete(_), StatusGap::Read) | (NotReady::Failed(_), StatusGap::Settled) => {
                let clock = *self.idle.lock().unwrap_or_else(PoisonError::into_inner);
                idle_pause(clock, self.idle_floor, Instant::now(), Some(end)).is_some()
            }
            _ => false,
        }
    }
}
