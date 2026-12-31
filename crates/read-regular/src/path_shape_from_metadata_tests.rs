// codechi:test zut
use crate::PathShape;
use std::{
    ffi::CString,
    fs,
    os::unix::{ffi::OsStrExt, net::UnixListener},
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn metadata_maps_to_shape() {
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("shape-metadata-{}-{stamp}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("file"), b"abc").unwrap();
    fs::create_dir(dir.join("folder")).unwrap();
    let fifo = CString::new(dir.join("fifo").as_os_str().as_bytes()).unwrap();
    // SAFETY: fifo is a NUL-terminated string that outlives the call.
    assert_eq!(unsafe { libc::mkfifo(fifo.as_ptr(), 0o600) }, 0);
    let _socket = UnixListener::bind(dir.join("socket")).unwrap();
    let rows = [
        ("file", PathShape::Regular),
        ("folder", PathShape::Directory),
        ("fifo", PathShape::Special),
        ("socket", PathShape::Special),
    ].map(|(name, expected)| (name, PathShape::from(&fs::metadata(dir.join(name)).unwrap()), expected));
    fs::remove_dir_all(dir).unwrap();
    let failures: Vec<_> = rows.into_iter()
        .filter(|(_, actual, expected)| actual != expected)
        .map(|(name, actual, expected)| format!("{name}: expected {expected:?}, got {actual:?}"))
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
