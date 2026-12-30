use super::SystemWatchClock;
use cjin_rows::{WatchClock, WatchEvent, WatchSignal};
use std::collections::VecDeque;
use std::sync::{Condvar, Mutex, PoisonError};
use std::time::Instant;

#[cfg(test)]
#[path = "files_watch_queue_tests.rs"]
mod files_watch_queue_tests;

#[derive(Default)]
pub(super) struct FilesWatchQueue {
    events: Mutex<VecDeque<WatchEvent>>,
    ready: Condvar,
}

impl FilesWatchQueue {
    pub(super) fn publish(&self, signals: Vec<WatchSignal>) {
        if signals.is_empty() {
            return;
        }
        let mut events = self.events.lock().unwrap_or_else(PoisonError::into_inner);
        let received = SystemWatchClock.now();
        events.extend(signals.into_iter().map(|signal| WatchEvent { received, signal }));
        self.ready.notify_all();
    }

    pub(super) fn next(&self, deadline: Option<Instant>) -> Option<WatchEvent> {
        let mut events = self.events.lock().unwrap_or_else(PoisonError::into_inner);
        while events.is_empty() {
            let remaining = deadline?.checked_duration_since(SystemWatchClock.now())?;
            if remaining.is_zero() {
                return None;
            }
            events = self.ready.wait_timeout(events, remaining).unwrap_or_else(PoisonError::into_inner).0;
        }
        events.pop_front()
    }
}
