use crate::CliTing;
use cjin_ting::TingError;
use std::time::{Duration, Instant};

pub const CATCH_UP: Duration = Duration::from_secs(30);

impl CliTing {
    pub(crate) fn catch_up(&self, left_out: &std::collections::BTreeSet<String>) -> Result<(), TingError> {
        let start = *self.window.get_or_init(Instant::now);
        let until = start + self.catch_up;
        let mut sync = None;
        let answer = self.poll_checkpoint(until, &mut sync, left_out);
        if let Some(mut child) = sync {
            if self.must_end() {
                cjin_runner::stop_tree(&mut child);
            } else {
                crate::watch_sync::watch_sync(child, Some(self.deadline.unwrap_or(until).min(until)));
            }
        }
        answer
    }
}
