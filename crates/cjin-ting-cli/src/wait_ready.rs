use crate::idle_pause::idle_pause;
use crate::kept_on_silent::kept_on_silent;
use crate::round_up_secs::round_up_secs;
use crate::{parse_status::REINDEX_RECOMMENDED, pause_before_ask::pause_before_ask, status_gap::StatusGap, CliTing};
use cjin_ting::{NotReady, NotYetWhy};
use std::process::Child;
use std::sync::PoisonError;
use std::time::{Duration, Instant};

impl CliTing {
    pub(crate) fn wait_ready(&self, until: Instant) -> Result<(), NotReady> {
        let end = self.deadline.map_or(until, |d| d.min(until));
        let mut sync = None;
        let answer = self.poll_ready(end, &mut sync);
        if let Some((child, family)) = sync.take() {
            if self.must_end() {
                crate::stop_sync::stop_sync(child, family);
            } else {
                self.watch_sync(child, family, Some(end));
            }
        }
        answer
    }

    fn poll_ready(&self, end: Instant, sync: &mut Option<(Child, cjin_runner::Family)>) -> Result<(), NotReady> {
        let mut last = None;
        loop {
            let (answer, gap) = self.status_read(Some(end));
            let state = match answer {
                Ok(()) => return Ok(()),
                Err(NotReady::Stale(why)) => self.catch_up_stale(why, end, sync)?,
                Err(silent @ (NotReady::Silent(_) | NotReady::NotYet(NotYetWhy::Silent(_)))) => kept_on_silent(last.take(), silent),
                Err(state) if self.asks_again(&state, gap, end) => state,
                Err(error) => return Err(error),
            };
            if !pause_before_ask(end) {
                return Err(state);
            }
            last = Some(state);
        }
    }

    fn catch_up_stale(
        &self,
        why: String,
        end: Instant,
        sync: &mut Option<(Child, cjin_runner::Family)>,
    ) -> Result<NotReady, NotReady> {
        let started = if why == REINDEX_RECOMMENDED { self.ensure_index(sync) } else { self.ensure_sync(sync) };
        match started {
            Ok(_) => Ok(NotReady::Stale(why)),
            Err(error) => Err(NotReady::from_error(error, Duration::from_secs(round_up_secs(
                self.ready_bound.min(end.saturating_duration_since(Instant::now())),
            )))),
        }
    }

    fn asks_again(&self, state: &NotReady, gap: StatusGap, end: Instant) -> bool {
        match (state, gap) {
            (NotReady::NotYet(_), StatusGap::Read) => {
                self.work_shown();
                true
            }
            (NotReady::NotYet(_), _) | (NotReady::Incomplete(_), StatusGap::Late | StatusGap::UnknownState) => true,
            (NotReady::Incomplete(_), StatusGap::Read) | (NotReady::Failed(_), StatusGap::Settled) => {
                let clock = *self.idle.lock().unwrap_or_else(PoisonError::into_inner);
                idle_pause(clock, Instant::now(), Some(end)).is_some()
            }
            _ => false,
        }
    }
}
