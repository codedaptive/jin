//! Expected paths are written out by hand: on unix the name's own bytes; off unix a UTF-8 name is that path and any
//! other bytes are Failed.

use crate::path_from_bytes::path_from_bytes;
use std::path::PathBuf;

#[cfg(unix)]
#[test]
fn a_non_utf8_name_keeps_its_bytes_on_unix() {
    use std::os::unix::ffi::OsStrExt;
    let path = path_from_bytes(b"caf\xe9.ts").expect("any bytes are a unix path");
    assert_eq!(path.as_os_str().as_bytes(), b"caf\xe9.ts");
}

#[test]
fn a_utf8_name_round_trips() {
    assert_eq!(path_from_bytes("src/caf\u{e9}.ts".as_bytes()), Ok(PathBuf::from("src/caf\u{e9}.ts")));
}

#[cfg(not(unix))]
#[test]
fn a_non_utf8_name_is_failed_off_unix() {
    use crate::VcsError;
    assert_eq!(path_from_bytes(b"caf\xe9.ts"), Err(VcsError::Failed("path is not valid UTF-8".into())));
}
