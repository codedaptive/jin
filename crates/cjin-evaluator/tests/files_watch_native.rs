use cjin_cases::{cannot_watch_fault, ToolFault};
use cjin_evaluator::watch::{FilesWatchSource, SystemWatchClock, TableWatcher};
use cjin_rows::{CannotWatch, WatchMode, WatchReport, Watcher};
use std::path::Path;
use std::time::{Duration, Instant};

fn assert_write_reported(relative: &str) {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join(relative);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, b"before").unwrap();
    let expected = plain_path::plain(&path.canonicalize().unwrap());
    let source = FilesWatchSource::new(&[relative.to_owned()].into());
    let clock = SystemWatchClock;
    let watcher = TableWatcher::new(WatchMode::Files, &source, &clock);
    watcher.start(&[tmp.path().to_path_buf()]).unwrap();
    std::fs::write(&path, b"changed").unwrap();
    let reports = watcher.drain_until(Instant::now() + Duration::from_secs(15));
    assert!(reports.iter().any(|report| match report {
        WatchReport::Written { path, .. } | WatchReport::Named { path, .. } => path == &expected,
        _ => false,
    }), "no report for {} in {reports:?}", expected.display());
}

#[test]
fn recursive_watch_reports_write_in_preexisting_nested_folder() {
    assert_write_reported("outer/inner/observed.txt");
}

#[test]
fn watch_reports_exact_path_of_root_file() {
    assert_write_reported("observed.txt");
}

#[test]
fn nonexistent_root_refuses_to_start_with_cannot_watch() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join(Path::new("missing"));
    let source = FilesWatchSource::new(&Default::default());
    let clock = SystemWatchClock;
    let watcher = TableWatcher::new(WatchMode::Files, &source, &clock);
    let refusal: CannotWatch = watcher.start(std::slice::from_ref(&root)).unwrap_err();
    assert_eq!(refusal.folder, root);
    let text = cannot_watch_fault(&refusal);
    assert_eq!(ToolFault::from_text(&text).unwrap().reason, "cannot-watch");
}
