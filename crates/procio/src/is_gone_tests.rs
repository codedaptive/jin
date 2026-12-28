// codechi:test zut
use super::gone;
use read_regular::{PathKind, PathShape};
use std::cell::Cell;
use std::io::{Error, ErrorKind};

#[test]
fn gone_reads_only_absent_removals_with_absent_looks_as_gone() {
    let rows = [
        ("not a directory, look absent", ErrorKind::NotADirectory, PathShape::Absent, true, true),
        ("not found, look absent", ErrorKind::NotFound, PathShape::Absent, true, true),
        ("not found, look present", ErrorKind::NotFound, PathShape::Regular, false, true),
        ("permission denied", ErrorKind::PermissionDenied, PathShape::Absent, false, false),
    ];
    for (label, kind, shape, expected, expected_look) in rows {
        let looked = Cell::new(false);
        let result = gone(PathKind::from(&Error::from(kind)), || {
            looked.set(true);
            shape
        });
        assert_eq!(result, expected, "{label}");
        assert_eq!(looked.get(), expected_look, "{label}");
    }
}

#[cfg(windows)]
#[test]
fn is_gone_windows_invalid_name_is_gone() {
    assert!(gone(PathKind::from(&Error::from_raw_os_error(123)), || PathShape::Absent));
}
