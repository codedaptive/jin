use super::missing;
use std::io::{Error, ErrorKind};

#[test]
fn only_not_found_and_not_a_directory_are_missing() {
    for (kind, expected) in [
        (ErrorKind::NotFound, true),
        (ErrorKind::NotADirectory, true),
        (ErrorKind::PermissionDenied, false),
        (ErrorKind::Other, false),
    ] {
        assert_eq!(missing(&Error::from(kind)), expected, "{kind:?}");
    }
}
