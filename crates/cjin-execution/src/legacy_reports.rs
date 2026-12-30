use crate::Execution;
use cjin_rows::{RunWatchReports, WatchMode, WatchedChanges};
use std::time::{Instant, SystemTime};

pub(crate) fn legacy_reports(ctx: &Execution<'_>, started: SystemTime, started_monotonic: Instant) -> Option<WatchedChanges> {
    let watcher = ctx.events.filter(|watcher| watcher.mode() == WatchMode::Legacy)?;
    match watcher.reports_for_run(started, started_monotonic) {
        RunWatchReports::Legacy(changes) => Some(changes),
        RunWatchReports::Off | RunWatchReports::Table(_) => Some(WatchedChanges { lost: true, ..Default::default() }),
    }
}

#[cfg(test)]
#[path = "legacy_reports_tests.rs"]
mod tests;
