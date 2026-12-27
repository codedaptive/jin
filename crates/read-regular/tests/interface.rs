// codechi:test rit
#![cfg(unix)]

use read_regular::{look, read_regular, shape, PathKind, PathRead, PathShape};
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

#[test]
fn shape_look_and_read_regular_agree() {
    // SAFETY: geteuid takes no arguments and has no memory safety requirements.
    let root = unsafe { libc::geteuid() } == 0;
    let (denied_kind, denied_read) = if root {
        (PathKind::Regular { readable: true }, PathRead::Bytes { bytes: b"secret".to_vec(), executable: false })
    } else {
        (PathKind::Regular { readable: false }, PathRead::Unreadable)
    };
    let dir = scratch("shape_look_read_agreement");
    fs::write(dir.join("file"), b"interface bytes").unwrap();
    fs::set_permissions(dir.join("file"), fs::Permissions::from_mode(0o755)).unwrap();
    fs::create_dir(dir.join("folder")).unwrap();
    let fifo = CString::new(dir.join("fifo").as_os_str().as_bytes()).unwrap();
    // SAFETY: fifo is a NUL-terminated string that outlives the call.
    let made = unsafe { libc::mkfifo(fifo.as_ptr(), 0o600) };
    let rows = [
        ("file", PathShape::Regular, PathKind::Regular { readable: true }, PathRead::Bytes { bytes: b"interface bytes".to_vec(), executable: true }),
        ("denied", PathShape::Regular, denied_kind, denied_read),
        ("fifo", PathShape::Special, PathKind::Special, PathRead::Special),
        ("folder", PathShape::Directory, PathKind::Directory, PathRead::Directory),
        ("missing", PathShape::Absent, PathKind::Absent, PathRead::Absent),
        ("loop", PathShape::Unreadable, PathKind::Unreadable, PathRead::Unreadable),
    ].map(|(name, expected_shape, expected_kind, expected_read)| {
        (name, expected_shape, expected_kind, expected_read,
            shape(&dir.join(name)), look(&dir.join(name)), read_regular(&dir.join(name)))
    });
    cleanup(&dir);
    assert_eq!(made, 0, "mkfifo");
    let failures: Vec<_> = rows.into_iter()
        .filter(|(_, expected_shape, expected_kind, expected_read, actual_shape, actual_kind, actual_read)| {
            actual_shape != expected_shape || actual_kind != expected_kind || actual_read != expected_read
        })
        .map(|(name, expected_shape, expected_kind, expected_read, actual_shape, actual_kind, actual_read)| {
            format!("{name}: expected {expected_shape:?}, {expected_kind:?}, {expected_read:?}; got {actual_shape:?}, {actual_kind:?}, {actual_read:?}")
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
