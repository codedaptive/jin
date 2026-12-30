use crate::watch::SystemWatchClock;
use cjin_rows::{WatchClock, WatchEvent};
use std::sync::PoisonError;
use std::time::Instant;

impl super::FilesWatchQueue {
    pub(in crate::watch) fn next(&self, deadline: Instant, wait: bool) -> Option<WatchEvent> {
        let mut events = self.events.lock().unwrap_or_else(PoisonError::into_inner);
        while wait && events.is_empty() {
            let remaining = deadline.saturating_duration_since(SystemWatchClock.now());
            if remaining.is_zero() {
                return None;
            }
            events = self.ready.wait_timeout(events, remaining).unwrap_or_else(PoisonError::into_inner).0;
        }
        if events.front()?.received > deadline {
            return None;
        }
        events.pop_front()
    }
}
