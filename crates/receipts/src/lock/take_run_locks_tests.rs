use std::fs;
use std::time::Duration;

use super::take_run_locks;

#[test]
fn writes_the_pid_only_to_locks_taken() {
    let assert_holder = |path| {
        let text = fs::read_to_string(path).unwrap();
        let mut fields = text.split_whitespace();
        assert_eq!(fields.next().unwrap().parse::<u32>().unwrap(), std::process::id());
        assert!(fields.next().unwrap().parse::<u64>().is_ok());
    };
    for parallel in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("lock");
        let check = dir.path().join("check");
        drop(take_run_locks(&folder, &check, parallel, Duration::ZERO, &mut |_| {}).unwrap());
        assert_holder(check);
        if parallel {
            assert!(!folder.exists());
        } else {
            assert_holder(folder);
        }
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
