use crate::CliTing;
use cjin_ting::TingError;
use std::time::{Duration, Instant};

pub const CATCH_UP: Duration = Duration::from_secs(30);

impl CliTing {
    pub(crate) fn catch_up(&self) -> Result<(), TingError> {
        let start = *self.window.get_or_init(Instant::now);
        let until = start + self.catch_up;
        let mut sync = None;
        let mut synced = false;
        let answer = self.poll_checkpoint(until, &mut sync, &mut synced);
        if let Some((mut child, mut family)) = sync {
            if self.must_end() {
                family.stop(&mut child);
            } else {
                crate::watch_sync::watch_sync(child, family, Some(self.deadline.unwrap_or(until).min(until)));
            }
        }
        answer
    }
}
