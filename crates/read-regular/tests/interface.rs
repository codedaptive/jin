// codechi:test rit
#![cfg(unix)]

use read_regular::{look, read_regular, PathKind, PathRead};
use std::{
    ffi::CString,
    fs,
    os::unix::{ffi::OsStrExt, fs::{symlink, PermissionsExt}},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

fn scratch(test: &str) -> PathBuf {
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("{test}-{}-{stamp}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("denied"), b"secret").unwrap();
    fs::set_permissions(dir.join("denied"), fs::Permissions::from_mode(0o000)).unwrap();
    symlink("loop", dir.join("loop")).unwrap();
    dir
}

fn cleanup(dir: &Path) {
    fs::set_permissions(dir.join("denied"), fs::Permissions::from_mode(0o600)).unwrap();
    fs::remove_dir_all(dir).unwrap();
}

fn is_root() -> bool {
    // SAFETY: geteuid takes no arguments and has no memory safety requirements.
    (unsafe { libc::geteuid() }) == 0
}

fn agree(kind: PathKind, read: &PathRead) -> bool {
    match kind {
        PathKind::Regular { readable: true } => matches!(read, PathRead::Bytes { .. }),
        PathKind::Regular { readable: false } => matches!(read, PathRead::Unreadable),
        PathKind::Directory => matches!(read, PathRead::Directory),
        PathKind::Special => matches!(read, PathRead::Special),
        PathKind::Absent => matches!(read, PathRead::Absent),
        PathKind::Unreadable => matches!(read, PathRead::Unreadable),
    }
}

#[test]
fn read_regular_gives_unreadable_where_bytes_may_not_be_read() {
    let dir = scratch("read_regular_unreadable");
    let root = is_root();
    if root {
        eprintln!("skipping denied: root reads a mode-000 file");
    }
    let rows: Vec<_> = ["denied", "loop"].into_iter()
        .filter(|name| *name != "denied" || !root)
        .map(|name| (name, read_regular(&dir.join(name))))
        .collect();
    cleanup(&dir);
    for (name, actual) in rows {
        assert_eq!(actual, PathRead::Unreadable, "{name}");
    }
}

#[test]
fn look_and_read_regular_agree() {
    let dir = scratch("look_read_agreement");
    fs::write(dir.join("file"), b"interface bytes").unwrap();
    fs::set_permissions(dir.join("file"), fs::Permissions::from_mode(0o755)).unwrap();
    fs::create_dir(dir.join("folder")).unwrap();
    let fifo = CString::new(dir.join("fifo").as_os_str().as_bytes()).unwrap();
    // SAFETY: fifo is a NUL-terminated string that outlives the call.
    let made = unsafe { libc::mkfifo(fifo.as_ptr(), 0o600) };
    let root = is_root();
    if root {
        eprintln!("skipping denied: root reads a mode-000 file");
    }
    let rows: Vec<_> = [
        ("file", PathKind::Regular { readable: true }),
        ("denied", PathKind::Regular { readable: false }),
        ("fifo", PathKind::Special),
        ("folder", PathKind::Directory),
        ("missing", PathKind::Absent),
        ("loop", PathKind::Unreadable),
    ].into_iter()
        .filter(|(name, _)| *name != "denied" || !root)
        .map(|(name, expected)| (name, expected, look(&dir.join(name)), read_regular(&dir.join(name))))
        .collect();
    cleanup(&dir);
    assert_eq!(made, 0, "mkfifo");
    for (name, expected, kind, read) in rows {
        assert_eq!(kind, expected, "{name}: look");
        assert!(agree(kind, &read), "{name}: {kind:?} and {read:?}");
        if name == "file" {
            assert_eq!(read, PathRead::Bytes { bytes: b"interface bytes".to_vec(), executable: true }, "{name}");
        }
    }
}
