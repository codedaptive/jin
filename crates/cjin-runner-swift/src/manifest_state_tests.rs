// codechi:test zut
use super::manifest_state;
use std::io::{Error, ErrorKind};

#[test]
fn manifest_state_marks_a_manifest_jin_may_not_read() {
    let cases: [(&str, std::io::Result<Vec<u8>>, &str); 3] = [
        ("read", Ok(b"x".to_vec()), "2d711642b726b04401627ca9fbac32f5c8530fb1903cc4db02258717921a4881"),
        ("denied", Err(Error::from(ErrorKind::PermissionDenied)), "unreadable:"),
        ("missing", Err(Error::from(ErrorKind::NotFound)), ""),
    ];
    let failed: Vec<_> = cases.into_iter().filter_map(|(name, read, want)| (manifest_state(read) != want).then_some(name)).collect();
    assert!(failed.is_empty(), "{failed:?}");
}
