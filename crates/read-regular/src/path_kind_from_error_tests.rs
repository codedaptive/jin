// codechi:test zut
use crate::PathKind;
use std::io::{Error, ErrorKind};

#[test]
fn path_kind_from_error_classifies_errors() {
    let rows = [
        (Error::from(ErrorKind::NotFound), PathKind::Absent),
        (Error::from(ErrorKind::NotADirectory), PathKind::Absent),
        (Error::from(ErrorKind::PermissionDenied), PathKind::Unreadable),
        (Error::from(ErrorKind::InvalidData), PathKind::Unreadable),
        (Error::from_raw_os_error(libc::EIO), PathKind::Unreadable),
        (Error::from_raw_os_error(libc::ELOOP), PathKind::Unreadable),
    ];
    for (error, expected) in rows {
        assert_eq!(PathKind::from(&error), expected, "{error:?}");
    }
}
