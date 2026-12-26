// codechi:test zut
use super::{opened, read_regular};
use crate::PathRead;
use std::{
    ffi::CString,
    fs,
    os::unix::{ffi::OsStrExt, net::UnixListener},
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
    fs::create_dir(dir.join("folder")).unwrap();
    let made = make_fifo(&dir.join("fifo"));
    let socket = UnixListener::bind(dir.join("socket"));
    let rows = [
        ("file", PathRead::Bytes(b"abc".to_vec())),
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

#[test]
fn opened_does_not_wait_on_a_fifo_that_replaced_the_file() {
    let dir = scratch("opened");
    let path = dir.join("file");
    fs::write(&path, b"abc").unwrap();
    let before = opened(&path);
    fs::remove_file(&path).unwrap();
    let made = make_fifo(&path);
    let after = opened(&path);
    fs::remove_dir_all(dir).unwrap();
    assert_eq!(made, 0);
    assert_eq!(before, PathRead::Bytes(b"abc".to_vec()));
    assert_eq!(after, PathRead::Special);
}
