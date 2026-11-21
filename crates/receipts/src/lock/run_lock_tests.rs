use std::time::Duration;

use super::acquire_lock;

#[test]
fn dropping_the_run_lock_lets_the_next_caller_in_without_waiting() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("lock");
    let lock = acquire_lock(&path, Duration::from_millis(2), &mut |_| {}).unwrap().lock;
    drop(lock);
    let next = acquire_lock(&path, Duration::from_millis(2), &mut |_| panic!("nothing holds the lock")).unwrap();
    assert!(!next.waited);
}
