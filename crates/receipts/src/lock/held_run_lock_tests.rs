use std::time::Duration;

use super::{acquire_lock, HeldRunLock};

#[test]
fn dropping_removes_the_identity_and_releases_the_lock() {
    let dir = tempfile::tempdir().unwrap();
    let lock = dir.path().join("lock");
    let holder = dir.path().join("holder");
    let held = acquire_lock(&lock, Duration::ZERO, &mut |_| panic!("first acquisition waited")).unwrap();
    let guard = HeldRunLock { held, holder: holder.clone() };
    std::fs::write(&holder, "42 1 -").unwrap();
    drop(guard);
    assert!(!holder.exists());
    let next = acquire_lock(&lock, Duration::ZERO, &mut |_| panic!("lock still held")).unwrap();
    assert!(!next.waited);
}
