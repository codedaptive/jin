// codechi:test zut
use super::shape;
use crate::{look, PathKind, PathShape};
use std::{
    ffi::CString,
    fs,
    os::unix::{ffi::OsStrExt, fs::{symlink, PermissionsExt}, net::UnixListener},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

fn scratch(test: &str) -> (PathBuf, UnixListener) {
    // SAFETY: geteuid takes no arguments and has no memory safety requirements.
    let uid = unsafe { libc::geteuid() };
    assert_ne!(uid, 0, "the mode-000 rows need a non-root user; run as non-root");
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("{test}-{}-{stamp}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("file"), b"abc").unwrap();
    fs::write(dir.join("denied"), b"abc").unwrap();
    fs::set_permissions(dir.join("denied"), fs::Permissions::from_mode(0o000)).unwrap();
    fs::create_dir(dir.join("folder")).unwrap();
    let fifo = CString::new(dir.join("fifo").as_os_str().as_bytes()).unwrap();
    // SAFETY: fifo is a NUL-terminated string that outlives the call.
    assert_eq!(unsafe { libc::mkfifo(fifo.as_ptr(), 0o600) }, 0);
    let socket = UnixListener::bind(dir.join("socket")).unwrap();
    symlink("loop", dir.join("loop")).unwrap();
    (dir, socket)
}

fn cleanup(dir: &Path) {
    fs::set_permissions(dir.join("denied"), fs::Permissions::from_mode(0o600)).unwrap();
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn shape_says_what_is_at_the_path() {
    let (dir, _socket) = scratch("shape");
    let rows = [
        ("file", PathShape::Regular),
        ("folder", PathShape::Directory),
        ("fifo", PathShape::Special),
        ("socket", PathShape::Special),
        ("missing", PathShape::Absent),
        ("file/x", PathShape::Absent),
        ("loop", PathShape::Unreadable),
        ("denied", PathShape::Regular),
    ].map(|(name, expected)| (name, shape(&dir.join(name)), expected));
    cleanup(&dir);
    let failures: Vec<_> = rows.into_iter().filter_map(|(name, actual, expected)| {
        (actual != expected).then(|| format!("{name}: expected {expected:?}, got {actual:?}"))
    }).collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn shape_and_look_agree_on_kind() {
    let (dir, _socket) = scratch("shape_look");
    let rows = [
        ("file", PathKind::Regular { readable: true }, PathShape::Regular),
        ("denied", PathKind::Regular { readable: false }, PathShape::Regular),
        ("folder", PathKind::Directory, PathShape::Directory),
        ("fifo", PathKind::Special, PathShape::Special),
        ("missing", PathKind::Absent, PathShape::Absent),
        ("loop", PathKind::Unreadable, PathShape::Unreadable),
    ].map(|(name, kind, expected)| (name, kind, expected, look(&dir.join(name)), shape(&dir.join(name))));
    cleanup(&dir);
    let failures: Vec<_> = rows.into_iter().filter_map(|(name, kind, expected, actual_kind, actual)| {
        (actual_kind != kind || actual != expected).then(|| {
            format!("{name}: expected {kind:?}, {expected:?}; got {actual_kind:?}, {actual:?}")
        })
    }).collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
