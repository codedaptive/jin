// codechi:test zit
use cjin_evaluator::watch::Changes;
#[cfg(not(windows))]
use notify::Event;
use notify::{EventHandler, RecursiveMode, Watcher};
use std::path::{Path, PathBuf};
#[cfg(not(windows))]
use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(not(windows))]
use std::sync::mpsc;
#[cfg(not(windows))]
use std::time::{Duration, SystemTime};

#[cfg(not(windows))]
const MARK_OBSERVATION_LIMIT: Duration = Duration::from_secs(15);
#[cfg(not(windows))]
const REPORT_RECEIVE_LIMIT: Duration = Duration::from_secs(5);
#[cfg(not(windows))]
const CONTROLLED_MARK_DEADLINE: Duration = Duration::from_secs(30);

struct RegisteredWatcher {
    folder: Option<PathBuf>,
}

impl Watcher for RegisteredWatcher {
    fn new<F: EventHandler>(_: F, _: notify::Config) -> notify::Result<Self> {
        unreachable!()
    }

    fn watch(&mut self, path: &Path, mode: RecursiveMode) -> notify::Result<()> {
        assert_eq!(mode, RecursiveMode::NonRecursive);
        self.folder = Some(path.to_path_buf());
        Ok(())
    }

    fn unwatch(&mut self, _: &Path) -> notify::Result<()> {
        Ok(())
    }

    fn kind() -> notify::WatcherKind {
        notify::WatcherKind::NullWatcher
    }
}

#[cfg(not(windows))]
static SWEPT: AtomicBool = AtomicBool::new(false);

#[cfg(not(windows))]
fn check_sweep(parent: &Path, prefix: &str, fields: usize) {
    assert_eq!(parent, std::env::temp_dir());
    assert_eq!(prefix, "jin-mark-");
    assert_eq!(fields, 4);
    SWEPT.store(true, Ordering::SeqCst);
}

#[cfg(not(windows))]
fn observed_mark(folder: &Path) -> PathBuf {
    let deadline = std::time::Instant::now() + MARK_OBSERVATION_LIMIT;
    loop {
        if let Some(entry) = std::fs::read_dir(folder).unwrap().next() {
            return entry.unwrap().path();
        }
        assert!(std::time::Instant::now() < deadline, "mark was not created");
        std::thread::sleep(Duration::from_millis(1));
    }
}

#[cfg(not(windows))]
fn close_with_report(changes: &Changes, folder: &Path, started: SystemTime) -> cjin_rows::WatchedChanges {
    std::thread::scope(|scope| {
        let (sent, received) = mpsc::channel();
        scope.spawn(move || sent.send(changes.since(started)).unwrap());
        let mark = observed_mark(folder);
        assert!(mark.is_file());
        changes.clone().handle_event(Ok(Event::new(notify::EventKind::Create(
            notify::event::CreateKind::File,
        )).add_path(mark.clone())));
        let snapshot = received.recv_timeout(REPORT_RECEIVE_LIMIT).unwrap();
        assert!(!mark.exists());
        assert!(snapshot.mark_error.is_none());
        snapshot
    })
}

#[cfg(not(windows))]
#[test]
fn missing_mark_makes_since_late_not_lost() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let changes = Changes::new(&top).unwrap().with_mark_deadline(Duration::ZERO);
    let mut watch = RegisteredWatcher { folder: None };
    changes.watch_marks(&mut watch, 123, |_, _, _| {}).unwrap();
    let started = SystemTime::now();

    let snapshot = changes.since(started);
    assert!(snapshot.late);
    assert!(!snapshot.lost);
    assert!(snapshot.mark_error.is_none());
}

#[cfg(not(windows))]
#[test]
fn late_mark_remains_late_not_lost_after_reports_resume() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let changes = Changes::new(&top).unwrap().with_mark_deadline(CONTROLLED_MARK_DEADLINE);
    let mut watch = RegisteredWatcher { folder: None };
    changes.watch_marks(&mut watch, 123, |_, _, _| {}).unwrap();
    let folder = watch.folder.as_ref().unwrap();
    let started = SystemTime::now();

    let timed_out = changes.clone().with_mark_deadline(Duration::ZERO).since(started);
    assert!(timed_out.late);
    assert!(!timed_out.lost);
    assert!(timed_out.mark_error.is_none());
    let resumed = close_with_report(&changes, folder, started);
    assert!(resumed.late);
    assert!(!resumed.lost);
}

#[cfg(not(windows))]
#[test]
fn mark_stays_until_its_watcher_report_then_is_removed() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let changes = Changes::new(&top).unwrap().with_mark_deadline(CONTROLLED_MARK_DEADLINE);
    let mut watch = RegisteredWatcher { folder: None };
    changes.watch_marks(&mut watch, 123, check_sweep).unwrap();
    assert!(SWEPT.load(Ordering::SeqCst));
    let folder = watch.folder.as_ref().unwrap().clone();
    let name = folder.file_name().unwrap().to_str().unwrap();
    let fields: Vec<_> = name.strip_prefix("jin-mark-").unwrap().split('-').collect();
    assert_eq!(fields.len(), 4);
    assert_eq!(fields[0], std::process::id().to_string());
    assert_eq!(fields[1], "123");
    assert!(fields.iter().all(|field| !field.is_empty() && field.bytes().all(|b| b.is_ascii_digit())));

    let snapshot = close_with_report(&changes, &folder, SystemTime::now());
    assert!(!snapshot.lost);
    assert!(!snapshot.late);
    assert!(snapshot.named.is_empty());
    assert!(snapshot.written.is_empty());
    drop(changes);
    assert!(!folder.exists());
}

#[cfg(not(windows))]
#[test]
fn rescan_then_late_mark_keeps_both_flags() {
    use notify::event::{EventKind, Flag};

    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let mut changes = Changes::new(&top).unwrap().with_mark_deadline(Duration::ZERO);
    let mut watch = RegisteredWatcher { folder: None };
    changes.watch_marks(&mut watch, 123, |_, _, _| {}).unwrap();
    let started = SystemTime::now();
    changes.handle_event(Ok(Event::new(EventKind::Other).set_flag(Flag::Rescan)));

    let snapshot = changes.since(started);
    assert!(snapshot.lost);
    assert!(snapshot.late);
    assert!(snapshot.mark_error.is_none());
}

#[cfg(not(windows))]
#[test]
fn changes_since_keeps_transient_names_before_mark() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    std::fs::create_dir(top.join("src")).unwrap();
    let changes = Changes::new(&top).unwrap().with_mark_deadline(CONTROLLED_MARK_DEADLINE);
    let mut watch = RegisteredWatcher { folder: None };
    changes.watch_marks(&mut watch, 123, |_, _, _| {}).unwrap();
    let started = SystemTime::now();
    for file in [top.join("src/first.rs"), top.join("src/second.rs")] {
        std::fs::write(&file, "new").unwrap();
        std::fs::remove_file(&file).unwrap();
        changes.clone().handle_event(Ok(Event::new(notify::EventKind::Remove(
            notify::event::RemoveKind::File,
        )).add_path(file)));
    }

    let snapshot = close_with_report(&changes, watch.folder.as_ref().unwrap(), started);
    assert!(!snapshot.lost);
    assert!(!snapshot.late);
    assert!(snapshot.named.contains("src/first.rs"), "{snapshot:?}");
    assert!(snapshot.named.contains("src/second.rs"), "{snapshot:?}");
}

#[cfg(windows)]
#[test]
fn watch_marks_registers_no_mark_folder_on_windows() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let changes = Changes::new(&top).unwrap();
    let mut watch = RegisteredWatcher { folder: None };
    changes.watch_marks(&mut watch, 123, |_, _, _| {}).unwrap();
    assert!(watch.folder.is_none());
}
