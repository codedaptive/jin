use crate::idle_pause::idle_pause;
use crate::kept_on_silent::kept_on_silent;
use crate::round_up_secs::round_up_secs;
use crate::{parse_status::REINDEX_RECOMMENDED, pause_before_ask::pause_before_ask, status_gap::StatusGap, CliTing};
use cjin_ting::{NotReady, NotYetWhy};
use std::process::Child;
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
        let from_error = |error| {
            NotReady::from_error(error, Duration::from_secs(round_up_secs(
                self.ready_bound.min(end.saturating_duration_since(Instant::now())),
            )))
        };
        let mut last = None;
        let mut indexed = false;
        let mut synced_here = false;
        let mut asked = None;
        let mut work_seen = false;
        loop {
            let (answer, gap) = self.status_read(Some(end));
            let state = match answer {
                Ok(()) => return Ok(()),
                Err(NotReady::Stale(why)) if why == REINDEX_RECOMMENDED => {
                    if !indexed {
                        let at = Instant::now();
                        indexed = self.ensure_index(sync).map_err(from_error)?;
                        if indexed {
                            asked = Some(at);
                            work_seen = false;
                        }
                    }
                    NotReady::Stale(why)
                }
                Err(stale @ NotReady::Stale(_)) => {
                    if !synced_here {
                        synced_here = true;
                        asked = Some(Instant::now());
                        work_seen = false;
                    }
                    self.ensure_sync(sync).map_err(from_error)?;
                    stale
                }
                Err(silent @ (NotReady::Silent(_) | NotReady::NotYet(NotYetWhy::Silent(_)))) => kept_on_silent(last.take(), silent),
                Err(pending @ NotReady::NotYet(_)) => {
                    work_seen |= asked.is_some();
                    pending
                }
                Err(late @ NotReady::Incomplete(_)) if gap == StatusGap::Late => late,
                Err(idle @ NotReady::Incomplete(_))
                    if gap == StatusGap::Read && idle_pause(asked, work_seen, Instant::now(), Some(end)).is_some() => idle,
                Err(error) => return Err(error),
            };
            if !pause_before_ask(end) {
                return Err(state);
            }
            last = Some(state);
        }
    }
}
