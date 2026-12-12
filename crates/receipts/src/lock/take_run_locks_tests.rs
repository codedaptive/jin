use std::fs;
use std::time::Duration;

use super::take_run_locks;

#[test]
fn writes_the_identity_only_to_locks_taken() {
    let pid = std::process::id();
    let started = crate::process::process_started(pid).map_or_else(|| "-".to_owned(), |v| v.to_string());
    for parallel in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("lock");
        let check = dir.path().join("check");
        let before = crate::platform::now_ms();
        let locks = take_run_locks(&folder, &check, parallel, Duration::ZERO, &mut |_| {}).unwrap();
        let after = crate::platform::now_ms();
        assert!(!locks.waited, "parallel={parallel}");
        let folder_holder = dir.path().join("holders/lock");
        let check_holder = dir.path().join("holders/check");
        for path in [&check_holder, &folder_holder] {
            if parallel && path == &folder_holder {
                assert!(!path.exists(), "{path:?}");
                continue;
            }
            let text = fs::read_to_string(path).unwrap();
            let taken = text.split_whitespace().nth(1).unwrap().parse::<u64>().unwrap();
            assert!((before..=after).contains(&taken), "{path:?}: {text}");
            assert_eq!(text, format!("{pid} {taken} {started}"), "{path:?}");
        }
        drop(locks);
        assert!(!check_holder.exists() && !folder_holder.exists(), "parallel={parallel}");
    }
}

#[test]
fn a_second_handle_waits_for_this_process() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("lock");
    let check = dir.path().join("check");
    let first = take_run_locks(&folder, &check, false, Duration::ZERO, &mut |_| {}).unwrap();
    let (release, signal) = std::sync::mpsc::channel();
    let holder = std::thread::spawn(move || {
        signal.recv().unwrap();
        drop(first);
    });
    let mut release = Some(release);
    let second = take_run_locks(&folder, &check, false, Duration::ZERO, &mut |_| {
        if let Some(sender) = release.take() {
            sender.send(()).unwrap();
        }
    }).unwrap();
    assert!(release.is_none());
    holder.join().unwrap();
    assert!(second.waited);
}

#[cfg(unix)]
#[test]
fn only_a_current_ancestor_identity_refuses_the_second_handle() {
    use super::{LockFailure, NestedRun};

    let parent = std::os::unix::process::parent_id();
    let started = crate::process::process_started(parent).unwrap();
    for (identity, nested) in [
        (format!("{parent} 1 {started}"), true),
        (format!("{parent} 1 18446744073709551615"), false),
        (format!("{parent} 1"), false),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("lock");
        let check = dir.path().join("check");
        let mut first = Some(take_run_locks(&folder, &check, false, Duration::ZERO, &mut |_| {}).unwrap());
        fs::write(dir.path().join("holders/lock"), &identity).unwrap();
        let second = take_run_locks(&folder, &check, false, Duration::ZERO, &mut |_| drop(first.take()));
        match second {
            Err(LockFailure::Folder(error)) if nested => {
                let refusal = error.get_ref().and_then(|e| e.downcast_ref::<NestedRun>());
                assert_eq!(refusal.map(|e| e.holder), Some(parent), "{identity}");
                assert!(first.is_some(), "{identity}");
            }
            Ok(locks) if !nested => assert!(locks.waited && first.is_none(), "{identity}"),
            result => panic!("{identity}: {result:?}"),
        }
    }
}

#[cfg(unix)]
#[test]
fn behind_an_older_ticket_only_a_busy_parent_lock_refuses() {
    use super::{LockFailure, NestedRun};
    use crate::process::process_started;

    let parent = std::os::unix::process::parent_id();
    let started = process_started(parent).unwrap();
    let pid = std::process::id();
    for busy in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("lock");
        let check = dir.path().join("check");
        let first = take_run_locks(&folder, &check, false, Duration::ZERO, &mut |_| {}).unwrap();
        let _guard = busy.then_some(first);
        fs::write(dir.path().join("holders/lock"), format!("{parent} 1 {started}")).unwrap();
        let older = dir.path().join("queue/lock").join(format!("{:020}-{pid:010}-{:010}", 0, 0));
        fs::write(&older, format!("{pid} {}", process_started(pid).unwrap())).unwrap();
        let second = take_run_locks(&folder, &check, false, Duration::ZERO, &mut |_| {
            assert!(!busy, "a nested caller must not wait");
            fs::remove_file(&older).unwrap();
        });
        match second {
            Ok(locks) if !busy => {
                assert!(locks.waited && !older.exists());
                assert_eq!(locks.held_since_ms, None);
            }
            Err(LockFailure::Folder(error)) if busy => {
                let refusal = error.get_ref().and_then(|e| e.downcast_ref::<NestedRun>());
                let lock = format!("{}/lock", dir.path().file_name().unwrap().to_string_lossy());
                assert_eq!(refusal, Some(&NestedRun { holder: parent, lock }));
            }
            result => panic!("busy={busy}: {result:?}"),
        }
    }
}
