use crate::{catch_up_error::CatchUpError, round_up_secs::round_up_secs, CliTing};
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

pub const CATCH_UP: Duration = Duration::from_secs(30);

impl CliTing {
    pub(crate) fn catch_up(&self, until: Option<Instant>, left_out: &BTreeSet<String>, reindex: bool) -> Result<(), CatchUpError> {
        let began = Instant::now();
        let stored = *self.call_end.lock().unwrap_or_else(|e| e.into_inner());
        let window = until.into_iter().chain(stored).min().unwrap_or(began + self.question_bound);
        let end = self.within(window);
        let lasts = round_up_secs(end.saturating_duration_since(began));
        if reindex {
            self.ask_until(window, until)?;
            self.may_catch_up(end)?;
        }
        let mut sync = None;
        let answer = self.poll_checkpoint(window, until, lasts, &mut sync, left_out);
        release(self, sync, end);
        answer?;
        let Some(until) = until.filter(|_| reindex) else {
            return Ok(());
        };
        let mut slot = None;
        let answer = self.reindex_when_fresh(until, &mut slot, left_out);
        release(self, slot, self.within(until));
        answer
    }
}

fn release(ting: &CliTing, slot: Option<(std::process::Child, cjin_runner::Family)>, end: Instant) {
    if let Some((child, family)) = slot {
        if ting.must_end() {
            crate::stop_sync::stop_sync(child, family);
        } else {
            ting.watch_sync(child, family, Some(end));
        }
    }
}
