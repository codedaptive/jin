use read_regular::PathShape;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub(super) struct WatchPaths<'a> {
    pub(super) roots: &'a [PathBuf],
    pub(super) tracked: Option<&'a BTreeSet<String>>,
}

impl WatchPaths<'_> {
    pub(super) fn relative(&self, path: &Path, include_cache_dir: bool) -> Option<String> {
        self.roots.iter().find_map(|root| super::relevant(root, path, self.tracked, include_cache_dir))
    }

    pub(super) fn record<T>(
        &self, paths: &[PathBuf], named: bool,
        is_mark: impl Fn(&Path) -> bool, project: impl Fn(&Path, String) -> T,
    ) -> Vec<T> {
        paths.iter()
            .filter(|path| !is_mark(path))
            .filter(|path| named || read_regular::shape(path) != PathShape::Directory)
            .filter_map(|path| self.relative(path, true).map(|rel| project(path, rel)))
            .collect()
    }
}

impl super::Changes {
    pub(super) fn record(&self, timed: Vec<(String, Option<SystemTime>)>, name_event: bool) {
        let mut changed = self.changed.lock().unwrap_or_else(|e| e.into_inner());
        if name_event {
            let mut named = self.named.lock().unwrap_or_else(|e| e.into_inner());
            for (path, time) in &timed {
                named.entry(path.clone()).or_default().push(*time);
            }
        }
        changed.extend(timed);
    }
}

#[cfg(test)]
#[path = "watch_record_tests.rs"]
mod watch_record_tests;
