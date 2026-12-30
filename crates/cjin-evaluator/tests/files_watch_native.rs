#![cfg(target_os = "macos")]

use cjin_evaluator::watch::FilesWatchSource;
use cjin_rows::{WatchEventSource, WatchMode, WatchSignal};
use std::time::{Duration, Instant};

#[test]
fn files_source_reports_a_write_under_the_registered_root() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let path = root.join("observed.txt");
    let source = FilesWatchSource::new(&["observed.txt".to_owned()].into());
    source.start(WatchMode::Files, std::slice::from_ref(&root)).unwrap();
    std::fs::write(&path, b"changed").unwrap();
    let deadline = Instant::now() + Duration::from_secs(15);
    let mut reports = Vec::new();
    while let Some(event) = source.next_until(deadline) {
        match event.signal {
            WatchSignal::Written(reported) | WatchSignal::Named(reported) if reported == path => return,
            other => reports.push(other),
        }
    }
    panic!("no report for {} in {reports:?}", path.display());
}
