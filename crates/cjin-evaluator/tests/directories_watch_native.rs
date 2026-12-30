use cjin_cases::{cannot_watch_fault, ToolFault};
use cjin_evaluator::watch::{DirectoriesWatchSource, SystemWatchClock, TableWatcher};
use cjin_rows::{CannotWatch, WatchEventSource, WatchMode, WatchSignal, Watcher};
use std::collections::BTreeSet;
use std::path::Path;
use std::time::{Duration, Instant};

fn wait_for_folder(source: &DirectoriesWatchSource, folder: &Path, expected: &str) {
    let deadline = Instant::now() + Duration::from_secs(15);
    while let Some(event) = source.next_until(deadline) {
        if let WatchSignal::Folder { folder: reported, names: Ok(names) } = event.signal {
            if reported == folder && names == BTreeSet::from([expected.to_owned()]) {
                return;
            }
        }
    }
    panic!("no folder report for {} containing {expected}", folder.display());
}

#[test]
fn nested_file_creation_reports_its_folder() {
    let tmp = tempfile::tempdir().unwrap();
    let folder = tmp.path().join("outer/inner");
    std::fs::create_dir_all(&folder).unwrap();
    let expected = plain_path::plain(&folder.canonicalize().unwrap());
    let source = DirectoriesWatchSource::new(&BTreeSet::new());
    let clock = SystemWatchClock;
    let watcher = TableWatcher::new(WatchMode::Directories, &source, &clock);
    watcher.start(&[tmp.path().to_path_buf()]).unwrap();
    std::fs::write(folder.join("observed.txt"), b"new").unwrap();
    wait_for_folder(&source, &expected, "observed.txt");
}

#[test]
fn rename_reports_its_folder_and_current_names() {
    let tmp = tempfile::tempdir().unwrap();
    let folder = tmp.path().join("nested");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("before.txt"), b"content").unwrap();
    let expected = plain_path::plain(&folder.canonicalize().unwrap());
    let source = DirectoriesWatchSource::new(&BTreeSet::new());
    let clock = SystemWatchClock;
    let watcher = TableWatcher::new(WatchMode::Directories, &source, &clock);
    watcher.start(&[tmp.path().to_path_buf()]).unwrap();
    std::fs::rename(folder.join("before.txt"), folder.join("after.txt")).unwrap();
    wait_for_folder(&source, &expected, "after.txt");
}

#[test]
fn missing_root_refuses_to_start_with_cannot_watch() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("missing");
    let source = DirectoriesWatchSource::new(&BTreeSet::new());
    let clock = SystemWatchClock;
    let watcher = TableWatcher::new(WatchMode::Directories, &source, &clock);
    let refusal: CannotWatch = watcher.start(std::slice::from_ref(&root)).unwrap_err();
    assert_eq!(refusal.folder, root);
    let text = cannot_watch_fault(&refusal);
    assert_eq!(ToolFault::from_text(&text).unwrap().reason, "cannot-watch");
}
