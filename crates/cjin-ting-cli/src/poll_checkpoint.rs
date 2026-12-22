use crate::{checkpoint::checkpoint, CliTing};
use cjin_ting::{NotYetWhy, TingError};
use std::process::Child;
use std::time::{Duration, Instant};

pub const PAUSE: Duration = Duration::from_millis(250);

impl CliTing {
    pub(crate) fn poll_checkpoint(
        &self,
        until: Instant,
        sync: &mut Option<(Child, cjin_runner::Family)>,
        synced: &mut bool,
    ) -> Result<(), TingError> {
        let window = (Instant::now() < until).then_some(until);
        let end = self.deadline.unwrap_or(until).min(until);
        let mut last = None;
        loop {
            let state = match checkpoint(self, window) {
                Ok(None) => return Ok(()),
                Ok(Some(state)) => state,
                Err(silent @ TingError::NotYet { why: NotYetWhy::Silent(_), .. }) => return Err(last.unwrap_or(silent)),
                Err(error) => return Err(error),
            };
            let now = Instant::now();
            if now >= end {
                return Err(state);
            }
            if matches!(state, TingError::Other(_)) {
                if self.deadline == Some(end) && now + PAUSE >= end {
                    if let Some((mut child, mut family)) = sync.take() {
                        family.stop(&mut child);
                    }
                    return Err(state);
                }
                self.ensure_sync(sync, synced)?;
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
