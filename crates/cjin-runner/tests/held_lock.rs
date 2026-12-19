// codechi:test zit
use std::fs::{File, TryLockError};

use cjin_runner::HeldLock;

#[test]
fn held_lock_releases_on_drop() {
    for row in ["held", "dropped", "copy kept"] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(".cjin-lock");
        let file = File::create(&path).unwrap();
        let copy = (row == "copy kept").then(|| file.try_clone().unwrap());
        let held = HeldLock::try_hold(file).unwrap();
        if row == "held" {
            let other = File::open(&path).unwrap();
            assert!(matches!(other.try_lock(), Err(TryLockError::WouldBlock)), "{row}");
            assert!(matches!(HeldLock::try_hold(other), Err(TryLockError::WouldBlock)), "{row}");
            drop(held);
        } else {
            drop(held);
            let other = File::open(&path).unwrap();
            assert!(other.try_lock().is_ok(), "{row}");
            drop(other);
        }
        drop(copy);
    }
}
