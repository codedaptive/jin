#![cfg(target_os = "macos")]

use cjin_evaluator::watch::{FilesWatchSource, SystemWatchClock, TableWatcher};
use cjin_rows::{WatchMode, WatchReport, Watcher};
use std::time::{Duration, Instant};

#[test]
fn files_source_reports_a_write_under_the_registered_root() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let path = root.join("observed.txt");
    let source = FilesWatchSource::new();
    let clock = SystemWatchClock;
    let watcher = TableWatcher::new(WatchMode::Files, &source, &clock);
    watcher.start(std::slice::from_ref(&root)).unwrap();
    std::fs::write(&path, b"changed").unwrap();
    let reports = watcher.drain_until(Instant::now() + Duration::from_secs(15));
    assert!(reports.iter().any(|report| match report {
        WatchReport::Written { path: reported, .. } | WatchReport::Named { path: reported, .. } => reported == &path,
        _ => false,
    }), "no report for {} in {reports:?}", path.display());
}
