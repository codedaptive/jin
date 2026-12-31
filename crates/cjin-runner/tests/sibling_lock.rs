// codechi:test zit
use cjin_runner::SiblingLock;
use std::{fs::{self, File, TryLockError}, io::ErrorKind};

#[test]
fn take_creates_and_holds_the_sibling_without_creating_the_folder() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("copy");
    let path = dir.path().join("copy.cjin-lock");
    let lock = SiblingLock::take(&folder).unwrap();
    assert_eq!(lock.path(), path);
    assert!(path.is_file());
    assert!(!folder.exists());
    assert!(matches!(File::open(&path).unwrap().try_lock(), Err(TryLockError::WouldBlock)));
    assert!(SiblingLock::take(&folder).is_err_and(|e| e.kind() == ErrorKind::AlreadyExists));
}

#[test]
fn existing_only_takes_a_free_regular_lock() {
    for (row, expected) in [("held", false), ("free", true), ("missing", false), ("directory", false)] {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("copy");
        let path = dir.path().join("copy.cjin-lock");
        let held = match row {
            "held" => Some(cjin_runner::HeldLock::try_hold(File::create(&path).unwrap()).unwrap()),
            "free" => { File::create(&path).unwrap(); None },
            "directory" => { fs::create_dir(&path).unwrap(); None },
            _ => None,
        };
        let lock = SiblingLock::existing(&folder);
        assert_eq!(lock.is_some(), expected, "{row}");
        if let Some(lock) = lock { assert_eq!(lock.path(), path, "{row}"); }
        drop(held);
    }
}

#[cfg(unix)]
#[test]
fn existing_refuses_a_link_to_a_free_lock() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("elsewhere");
    File::create(&target).unwrap();
    std::os::unix::fs::symlink(&target, dir.path().join("copy.cjin-lock")).unwrap();
    assert!(SiblingLock::existing(&dir.path().join("copy")).is_none());
    assert!(File::open(&target).unwrap().try_lock().is_ok());
}

#[test]
fn drop_removes_the_lock_only_after_the_folder_is_gone() {
    for (row, folder_stays) in [("gone", false), ("present", true)] {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("copy");
        let path = dir.path().join("copy.cjin-lock");
        let lock = SiblingLock::take(&folder).unwrap();
        fs::create_dir(&folder).unwrap();
        if !folder_stays { fs::remove_dir(&folder).unwrap(); }
        drop(lock);
        assert_eq!(path.exists(), folder_stays, "{row}");
        if folder_stays { assert!(File::open(&path).unwrap().try_lock().is_ok(), "{row}"); }
    }
}
