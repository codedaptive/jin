// codechi:test zut
use super::look;
use crate::PathKind;
use std::{
    ffi::CString,
    fs,
    os::unix::{ffi::OsStrExt, fs::{symlink, PermissionsExt}, net::UnixListener},
};

#[test]
fn look_says_what_is_at_the_path() {
    let dir = std::env::temp_dir().join(format!("look-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("file"), b"abc").unwrap();
    fs::write(dir.join("denied"), b"abc").unwrap();
    fs::set_permissions(dir.join("denied"), fs::Permissions::from_mode(0o000)).unwrap();
    fs::create_dir(dir.join("folder")).unwrap();
    let fifo = CString::new(dir.join("fifo").as_os_str().as_bytes()).unwrap();
    // SAFETY: `fifo` is a NUL-terminated string that outlives the call.
    let made = unsafe { libc::mkfifo(fifo.as_ptr(), 0o600) };
    let socket = UnixListener::bind(dir.join("socket"));
    symlink("loop", dir.join("loop")).unwrap();
    // SAFETY: geteuid takes no arguments and has no memory safety requirements.
    let root = unsafe { libc::geteuid() } == 0;
    let denied = if root {
        PathKind::Regular { readable: true }
    } else {
        PathKind::Regular { readable: false }
    };
    let rows = [
        ("file", PathKind::Regular { readable: true }),
        ("folder", PathKind::Directory),
        ("fifo", PathKind::Special),
        ("socket", PathKind::Special),
        ("missing", PathKind::Absent),
        ("file/x", PathKind::Absent),
        ("denied", denied),
        ("loop", PathKind::Unreadable),
    ].map(|(name, expected)| (name, look(&dir.join(name)), expected));
    fs::set_permissions(dir.join("denied"), fs::Permissions::from_mode(0o600)).unwrap();
    fs::remove_dir_all(dir).unwrap();
    assert_eq!(made, 0);
    socket.unwrap();
    for (name, actual, expected) in rows {
        assert_eq!(actual, expected, "{name}");
    }
}
