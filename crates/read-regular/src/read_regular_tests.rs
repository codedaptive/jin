// codechi:test zut
use super::read_regular;
use crate::PathRead;
use std::{
    ffi::CString,
    fs,
    os::unix::{ffi::OsStrExt, fs::PermissionsExt, net::UnixListener},
    path::{Path, PathBuf},
};

fn scratch(test: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("{test}-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    dir
}

fn make_fifo(path: &Path) -> i32 {
    let name = CString::new(path.as_os_str().as_bytes()).unwrap();
    // SAFETY: `name` is a NUL-terminated string that outlives the call.
    unsafe { libc::mkfifo(name.as_ptr(), 0o600) }
}

#[test]
fn read_regular_says_what_is_at_the_path() {
    let dir = scratch("read_regular");
    fs::write(dir.join("file"), b"abc").unwrap();
    fs::set_permissions(dir.join("file"), fs::Permissions::from_mode(0o644)).unwrap();
    fs::write(dir.join("executable"), b"run").unwrap();
    fs::set_permissions(dir.join("executable"), fs::Permissions::from_mode(0o755)).unwrap();
    fs::create_dir(dir.join("folder")).unwrap();
    let made = make_fifo(&dir.join("fifo"));
    let socket = UnixListener::bind(dir.join("socket"));
    let rows = [
        ("file", PathRead::Bytes { bytes: b"abc".to_vec(), executable: false }),
        ("executable", PathRead::Bytes { bytes: b"run".to_vec(), executable: true }),
        ("fifo", PathRead::Special),
        ("socket", PathRead::Special),
        ("folder", PathRead::Directory),
        ("missing", PathRead::Absent),
        ("file/x", PathRead::Absent),
    ]
    .map(|(name, expected)| (name, read_regular(&dir.join(name)), expected));
    fs::remove_dir_all(dir).unwrap();
    assert_eq!(made, 0);
    socket.unwrap();
    for (name, actual, expected) in rows {
        assert_eq!(actual, expected, "{name}");
    }
}

