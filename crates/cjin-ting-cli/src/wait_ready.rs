use crate::{parse_status::REINDEX_RECOMMENDED, pause_before_ask::pause_before_ask, status_gap::StatusGap, CliTing};
use cjin_ting::{NotReady, NotYetWhy};
use std::process::Child;
use std::time::Instant;

impl CliTing {
    pub(crate) fn wait_ready(&self, until: Instant) -> Result<(), NotReady> {
        let end = self.deadline.map_or(until, |d| d.min(until));
        let mut sync = None;
        let answer = self.poll_ready(end, &mut sync);
        if let Some(mut child) = sync.take() {
            if self.must_end() {
                cjin_runner::stop_tree(&mut child);
            } else {
                crate::watch_sync::watch_sync(child, Some(end));
            }
        }
        answer
    }

    fn poll_ready(&self, end: Instant, sync: &mut Option<Child>) -> Result<(), NotReady> {
        let mut last = None;
        let mut indexed = false;
        loop {
            let (answer, gap) = self.status_read(Some(end));
            let state = match answer {
                Ok(()) => return Ok(()),
                Err(NotReady::Stale(why)) if why == REINDEX_RECOMMENDED => {
                    if !indexed {
                        indexed = self.ensure_index(sync).map_err(|e| NotReady::from_error(e, self.ready_bound))?;
                    }
                    NotReady::Stale(why)
                }
                Err(stale @ NotReady::Stale(_)) => {
                    self.ensure_sync(sync).map_err(|e| NotReady::from_error(e, self.ready_bound))?;
                    stale
                }
                Err(silent @ (NotReady::Silent(_) | NotReady::NotYet(NotYetWhy::Silent(_)))) => {
                    last.take().unwrap_or(silent)
                }
                Err(pending @ NotReady::NotYet(_)) => pending,
                Err(late @ NotReady::Incomplete(_)) if gap == StatusGap::Late => late,
                Err(error) => return Err(error),
            };
            if !pause_before_ask(end) {
                return Err(state);
            }
            last = Some(state);
        }
    }
}
