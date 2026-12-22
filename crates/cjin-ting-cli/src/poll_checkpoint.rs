use crate::{checkpoint::checkpoint, CliTing};
use cjin_ting::{is_left_out, NotYetWhy, TingError};
use std::collections::BTreeSet;
use std::process::Child;
use std::time::{Duration, Instant};

pub const PAUSE: Duration = Duration::from_millis(250);

impl CliTing {
    pub(crate) fn poll_checkpoint(
        &self,
        until: Instant,
        sync: &mut Option<(Child, cjin_runner::Family)>,
        left_out: &BTreeSet<String>,
    ) -> Result<(), TingError> {
        let window = (Instant::now() < until).then_some(until);
        let end = self.deadline.unwrap_or(until).min(until);
        let mut last = None;
        loop {
            let (state, names) = match checkpoint(self, window) {
                Ok(None) => return Ok(()),
                Ok(Some(state)) => state,
                Err(silent @ TingError::NotYet { why: NotYetWhy::Silent(_), .. }) => return Err(last.unwrap_or(silent)),
                Err(error) => return Err(error),
            };
            if names.is_some_and(|names| names.iter().all(|name| is_left_out(name, left_out))) {
                return Ok(());
            }
            let now = Instant::now();
            if now >= end {
                return Err(state);
            }
            if matches!(state, TingError::Other(_)) {
                if self.deadline == Some(end) && now + PAUSE >= end {
                    if let Some((child, family)) = sync.take() {
                        crate::stop_sync::stop_sync(child, family);
                    }
                    return Err(state);
                }
                self.ensure_sync(sync)?;
            } else if now + PAUSE >= until {
                return Err(state);
            }
            std::thread::sleep(PAUSE.min(end.saturating_duration_since(Instant::now())));
            if Instant::now() >= end {
                return Err(state);
            }
            last = Some(state);
        }
    }
}
