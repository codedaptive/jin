use crate::{catch_up_error::CatchUpError, checkpoint::checkpoint, CliTing};
use cjin_ting::{all_left_out, NotYetWhy, TingError};
use std::collections::BTreeSet;
use std::process::Child;
use std::time::{Duration, Instant};

pub const PAUSE: Duration = Duration::from_millis(250);

impl CliTing {
    pub(crate) fn poll_checkpoint(
        &self,
        window: Instant,
        until: Option<Instant>,
        lasts: u64,
        sync: &mut Option<(Child, cjin_runner::Family)>,
        left_out: &BTreeSet<String>,
    ) -> Result<(), CatchUpError> {
        let cap = Some(self.ask_until(window, until)?);
        let end = self.within(window);
        let ended = |state: CatchUpError| self.cut_or(Some(window), state);
        let mut last = None;
        loop {
            let state = match checkpoint(self, cap, lasts) {
                Ok(Some((state, names))) if !names.as_ref().is_some_and(|names| all_left_out(names, 0, left_out)) => state,
                Ok(_) => return Ok(()),
                Err(silent @ TingError::NotYet { why: NotYetWhy::Silent(_), .. }) => {
                    return Err(last.unwrap_or(CatchUpError::Unchanged(silent)));
                }
                Err(error) => return Err(CatchUpError::Unchanged(error)),
            };
            let now = Instant::now();
            if now >= end {
                return Err(ended(state));
            }
            if matches!(state, CatchUpError::Behind(_)) {
                if self.deadline == Some(end) && now + PAUSE >= end {
                    if let Some((child, family)) = sync.take() {
                        crate::stop_sync::stop_sync(child, family);
                    }
                    return Err(ended(state));
                }
                self.ensure_sync(sync).map_err(CatchUpError::Unchanged)?;
            } else if now + PAUSE >= end {
                return Err(ended(state));
            }
            std::thread::sleep(PAUSE.min(end.saturating_duration_since(Instant::now())));
            if Instant::now() >= end {
                return Err(ended(state));
            }
            last = Some(state);
        }
    }
}
