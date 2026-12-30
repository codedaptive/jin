use cjin_rows::{CannotWatch, RunWatchReports, WatchMode, WatchReport, WatchedChanges, Watcher};
use std::path::PathBuf;
use std::time::{Instant, SystemTime};

pub(crate) struct LegacyWatcher<'a>(pub(crate) &'a (dyn Fn(SystemTime) -> WatchedChanges + Sync));

impl Watcher for LegacyWatcher<'_> {
    fn mode(&self) -> WatchMode { WatchMode::Legacy }

    fn start(&self, _: &[PathBuf]) -> Result<(), CannotWatch> { unreachable!() }

    fn reports_for_run(&self, started: SystemTime, _: Instant) -> RunWatchReports {
        RunWatchReports::Legacy((self.0)(started))
    }

    fn drain_until(&self, _: Instant) -> Vec<WatchReport> { unreachable!() }
}
