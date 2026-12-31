// codechi:test zut
use super::kind_of;
use crate::PathKind;
use std::io::{Error, ErrorKind};

#[test]
fn kind_of_reads_the_raw_invalid_name_code_absent_only_on_windows() {
    for (kind, code, windows, expected) in [
        (ErrorKind::InvalidFilename, Some(123), true, PathKind::Absent),
        (ErrorKind::InvalidFilename, Some(206), true, PathKind::Unreadable),
        (ErrorKind::InvalidFilename, None, true, PathKind::Unreadable),
        (ErrorKind::Other, Some(123), false, PathKind::Unreadable),
    ] {
        assert_eq!(kind_of(kind, code, windows), expected, "{kind:?} {code:?} windows={windows}");
    }
}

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
