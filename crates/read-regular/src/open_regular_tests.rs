// codechi:test zut
use super::opened;
use crate::PathKind;
use std::{ffi::CString, fs, os::unix::{ffi::OsStrExt, net::UnixListener}};

#[test]
fn opened_does_not_wait_on_a_fifo_that_replaced_the_file() {
    let dir = std::env::temp_dir().join(format!("opened-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let path = dir.join("file");
    fs::write(&path, b"abc").unwrap();
    let before = opened(&path);
    fs::remove_file(&path).unwrap();
    let name = CString::new(path.as_os_str().as_bytes()).unwrap();
    // SAFETY: `name` is a NUL-terminated string that outlives the call.
    let made = unsafe { libc::mkfifo(name.as_ptr(), 0o600) };
    let after = opened(&path);
    let socket = UnixListener::bind(dir.join("socket"));
    let at_socket = opened(&dir.join("socket"));
    fs::remove_dir_all(dir).unwrap();
    assert_eq!(made, 0);
    socket.unwrap();
    assert!(before.is_ok(), "{before:?}");
    assert!(matches!(after, Err(PathKind::Special)), "{after:?}");
    assert!(matches!(at_socket, Err(PathKind::Special)), "{at_socket:?}");
}
