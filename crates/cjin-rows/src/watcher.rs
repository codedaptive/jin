use crate::{CannotWatch, RunWatchReports, WatchMode, WatchReport};
use std::path::PathBuf;
use std::time::{Instant, SystemTime};

pub trait Watcher: Sync {
    fn mode(&self) -> WatchMode;
    fn start(&self, roots: &[PathBuf]) -> Result<(), CannotWatch>;
    fn reports_for_run(&self, started: SystemTime, started_monotonic: Instant) -> RunWatchReports;
    fn drain_until(&self, deadline: Instant) -> Vec<WatchReport>;
}
