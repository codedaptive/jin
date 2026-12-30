use crate::kept_since::kept_since;
use cjin_rows::WatchedChanges;
use std::sync::atomic::Ordering;
use std::time::SystemTime;

impl super::Changes {
    pub(super) fn seen(&self, started: SystemTime) -> WatchedChanges {
        let changed = self.changed.lock().unwrap_or_else(|e| e.into_inner());
        let named = self.named.lock().unwrap_or_else(|e| e.into_inner());
        WatchedChanges {
            written: changed.iter()
                .filter(|(_, time)| kept_since(**time, started))
                .map(|(path, _)| path.clone())
                .collect(),
            named: named.iter()
                .filter(|(_, times)| times.iter().any(|time| kept_since(*time, started)))
                .map(|(path, _)| path.clone())
                .collect(),
            lost: self.lost.load(Ordering::SeqCst),
            late: self.late.load(Ordering::SeqCst),
            mark_error: self.mark_error.get().cloned(),
        }
    }
}

#[cfg(test)]
#[path = "watch_seen_tests.rs"]
mod watch_seen_tests;
