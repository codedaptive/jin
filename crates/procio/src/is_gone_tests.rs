// codechi:test zut
use super::look_gone;
use std::io::{Error, ErrorKind};

#[test]
fn look_gone_reads_only_absent_looks_as_gone() {
    let rows = [
        ("look not found", Some(ErrorKind::NotFound), true),
        ("look not a directory", Some(ErrorKind::NotADirectory), true),
        ("look permission denied", Some(ErrorKind::PermissionDenied), false),
        ("look succeeded", None, false),
    ];
    for (label, look, expected) in rows {
        let look = look.map(Error::from);
        assert_eq!(look_gone(look.as_ref()), expected, "{label}");
    }
}
