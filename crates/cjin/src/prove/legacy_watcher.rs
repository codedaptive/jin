use cjin_evaluator::watch::Changes;
use cjin_rows::{CannotWatch, RunWatchReports, WatchMode, WatchReport, Watcher};
use std::{path::PathBuf, time::{Instant, SystemTime}};

pub(super) struct LegacyWatcher<'a> {
    pub(super) changes: &'a Changes,
}

impl Watcher for LegacyWatcher<'_> {
    fn mode(&self) -> WatchMode { WatchMode::Legacy }

    fn start(&self, roots: &[PathBuf]) -> Result<(), CannotWatch> {
        roots.first().map_or(Ok(()), |root| {
            Err(CannotWatch { folder: root.clone(), cause: "the legacy watch takes no new folders".to_string() })
        })
    }

    fn reports_for_run(&self, started: SystemTime, _: Instant) -> RunWatchReports {
        RunWatchReports::Legacy(self.changes.since(started))
    }

    fn drain_until(&self, _: Instant) -> Vec<WatchReport> { Vec::new() }
}

#[cfg(test)]
#[path = "legacy_watcher_tests.rs"]
mod legacy_watcher_tests;
