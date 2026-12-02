use std::time::Duration;

use super::acquire_lock;

#[test]
fn the_lock_inside_holds_until_the_lock_held_is_dropped() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("lock");
    let held = acquire_lock(&path, Duration::from_millis(2), &mut |_| {}).unwrap();
    let mut waits = 0;
    let mut holder = Some(held.lock);
    let second = acquire_lock(&path, Duration::from_millis(2), &mut |_| {
        waits += 1;
        drop(holder.take());
    })
    .unwrap();
    assert!(second.waited);
    assert_eq!(waits, 1);
}
