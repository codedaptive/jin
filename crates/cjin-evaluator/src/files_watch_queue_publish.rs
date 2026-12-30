use crate::watch::SystemWatchClock;
use cjin_rows::{WatchClock, WatchEvent, WatchSignal};
use std::sync::PoisonError;

impl super::FilesWatchQueue {
    pub(in crate::watch) fn publish(&self, signals: Vec<WatchSignal>) {
        if signals.is_empty() {
            return;
        }
        let mut events = self.events.lock().unwrap_or_else(PoisonError::into_inner);
        let received = SystemWatchClock.now();
        events.extend(signals.into_iter().map(|signal| WatchEvent { received, signal }));
        self.ready.notify_all();
    }
}
