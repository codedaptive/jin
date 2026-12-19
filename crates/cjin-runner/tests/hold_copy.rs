// codechi:test zit
use cjin_runner::hold_copy;
use std::fs::{self, File, TryLockError};
use std::io::ErrorKind;

#[test]
fn hold_copy_holds_the_folder() {
    for row in ["held", "dropped", "existing"] {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path();
        let lock = folder.join(".cjin-lock");
        let held = hold_copy(folder).unwrap();
        if row == "held" {
            let other = File::open(lock).unwrap();
            assert!(matches!(other.try_lock(), Err(TryLockError::WouldBlock)), "{row}");
            assert_eq!(fs::read_to_string(folder.join(".cjin-holder")).unwrap(),
                       format!("cjin {}", std::process::id()), "{row}");
            continue;
        }
        drop(held);
        if row == "dropped" {
            assert!(File::open(lock).unwrap().try_lock().is_ok(), "{row}");
        } else {
            assert!(hold_copy(folder).is_err_and(|e| e.kind() == ErrorKind::AlreadyExists), "{row}");
        }
    }
}
