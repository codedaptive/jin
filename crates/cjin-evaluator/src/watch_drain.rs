use cjin_rows::WatchedChanges;
use std::path::Path;
use std::sync::atomic::Ordering;

impl super::Changes {
    pub(super) fn drain(&self) -> WatchedChanges {
        let (written, named) = {
            let mut changed = self.changed.lock().unwrap_or_else(|e| e.into_inner());
            let mut named = self.named.lock().unwrap_or_else(|e| e.into_inner());
            (std::mem::take(&mut *changed), std::mem::take(&mut *named))
        };
        let keep = |path: &String| !Path::new(path).ends_with(cjin_tree::BYTECODE_CACHE);
        WatchedChanges {
            written: written.into_keys().filter(keep).collect(),
            named: named.into_keys().filter(keep).collect(),
            lost: self.lost.load(Ordering::SeqCst),
        }
    }
}

#[cfg(test)]
#[path = "watch_drain_tests.rs"]
mod watch_drain_tests;
