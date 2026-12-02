use std::cell::Cell;
use std::time::Duration;

use super::acquire_lock;

/// A few milliseconds, so a test that waits finishes at once.
const INTERVAL: Duration = Duration::from_millis(2);

#[test]
fn an_uncontended_lock_is_taken_without_waiting() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("lock");
    let calls = Cell::new(0);
    let held = acquire_lock(&path, INTERVAL, &mut |_| calls.set(calls.get() + 1)).unwrap();
    assert!(!held.waited);
    assert_eq!(calls.get(), 0);
    assert!(path.is_file(), "the lock file is made when missing");
}

#[test]
fn a_second_open_in_the_same_process_waits_until_the_first_is_dropped() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("lock");
    let mut first = Some(acquire_lock(&path, INTERVAL, &mut |_| {}).unwrap());
    let mut reports = Vec::new();
    // The first report lets the first holder go, so the second can take the lock only by waiting for it.
    let second = acquire_lock(&path, INTERVAL, &mut |elapsed| {
        reports.push(elapsed);
        drop(first.take());
    })
    .unwrap();
    assert!(second.waited);
    assert_eq!(reports.len(), 1, "one report, then the lock was free: {reports:?}");
    assert!(reports[0] >= INTERVAL, "a report comes only after a whole interval: {reports:?}");
    assert!(first.is_none());
}

#[test]
fn a_waiter_reports_once_per_interval_while_the_lock_is_held() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("lock");
    let mut first = Some(acquire_lock(&path, INTERVAL, &mut |_| {}).unwrap());
    let mut reports = Vec::new();
    let second = acquire_lock(&path, INTERVAL, &mut |elapsed| {
        reports.push(elapsed);
        if reports.len() == 3 {
            drop(first.take());
        }
    })
    .unwrap();
    assert!(second.waited);
    assert_eq!(reports.len(), 3);
    assert!(reports.windows(2).all(|pair| pair[1] >= pair[0] + INTERVAL), "an interval apart: {reports:?}");
}

#[test]
fn a_dropped_lock_is_free_for_the_next_caller() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("lock");
    drop(acquire_lock(&path, INTERVAL, &mut |_| {}).unwrap());
    let again = acquire_lock(&path, INTERVAL, &mut |_| panic!("the lock was free; nothing to wait for")).unwrap();
    assert!(!again.waited);
}

#[test]
fn a_lock_held_by_another_thread_is_waited_for() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("lock");
    let first = acquire_lock(&path, INTERVAL, &mut |_| {}).unwrap();
    let (release, released) = std::sync::mpsc::channel::<()>();
    let holder = std::thread::spawn(move || {
        released.recv().unwrap();
        drop(first);
    });
    let mut asked = false;
    let second = acquire_lock(&path, INTERVAL, &mut |_| {
        if !asked {
            release.send(()).unwrap();
            asked = true;
        }
    })
    .unwrap();
    holder.join().unwrap();
    assert!(second.waited);
}

#[test]
fn a_lock_in_a_missing_folder_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("no-such-folder").join("lock");
    assert!(acquire_lock(&path, INTERVAL, &mut |_| {}).is_err());
}
