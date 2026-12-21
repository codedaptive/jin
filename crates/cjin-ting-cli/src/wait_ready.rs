use crate::{CliTing, PAUSE};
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
        loop {
            let state = match self.status(Some(end)) {
                Ok(()) => return Ok(()),
                Err(silent @ (NotReady::Silent(_) | NotReady::NotYet(NotYetWhy::Silent(_))))
                    if Instant::now() >= end => return Err(last.unwrap_or(silent)),
                Err(stale @ NotReady::Stale(_)) => {
                    self.ensure_sync(sync).map_err(|e| NotReady::from_error(e, self.ready_bound))?;
                    stale
                }
                Err(pending @ NotReady::NotYet(NotYetWhy::Building | NotYetWhy::Queued(_))) => pending,
                Err(error) => return Err(error),
            };
            if Instant::now() + PAUSE >= end || cjin_runner::stop_requested() {
                return Err(state);
            }
            std::thread::sleep(PAUSE.min(end.saturating_duration_since(Instant::now())));
            if Instant::now() >= end || cjin_runner::stop_requested() {
                return Err(state);
            }
            last = Some(state);
        }
    }
}
