use crate::{ScriptedWait, WaitEnd};
use std::time::Instant;

impl ScriptedWait {
    pub fn wait(
        &mut self, until: Option<Instant>, signals: impl Fn() -> (bool, bool),
    ) -> (Result<WaitEnd, String>, Vec<bool>) {
        let mut ends = Vec::new();
        let stop_at = self.stop_at;
        let end = crate::wait_stoppable::wait_on(
            self, until, signals, move || stop_at, |after_stop| ends.push(after_stop));
        (end, ends)
    }
}
