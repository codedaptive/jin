use cjin_execution::{own_write_unchanged, OwnWrite, Written};
use cjin_rows::{CannotWatch, RunWatchReports, WatchMode, WatchReport, Watcher};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Instant, SystemTime};

pub(super) struct LegacyListing<'a> {
    pub(super) watcher: &'a dyn Watcher,
    pub(super) locks: &'a Mutex<BTreeMap<String, OwnWrite>>,
    pub(super) current: &'a (dyn Fn(&str) -> (Option<Written>, String) + Sync),
}

impl Watcher for LegacyListing<'_> {
    fn mode(&self) -> WatchMode { self.watcher.mode() }

    fn start(&self, roots: &[PathBuf]) -> Result<(), CannotWatch> { self.watcher.start(roots) }

    fn reports_for_run(&self, started: SystemTime, started_monotonic: Instant) -> RunWatchReports {
        let mut reports = self.watcher.reports_for_run(started, started_monotonic);
        let RunWatchReports::Legacy(changes) = &mut reports else { return reports };
        if changes.named.is_empty() {
            return reports;
        }
        let locks = self.locks.lock().unwrap_or_else(|e| e.into_inner()).clone();
        changes.named.retain(|name| {
            let Some(record) = locks.get(name) else { return true };
            let (written, hash) = (self.current)(name);
            own_write_unchanged(record, written, &hash).is_none()
        });
        reports
    }

    fn drain_until(&self, deadline: Instant) -> Vec<WatchReport> { self.watcher.drain_until(deadline) }
}
