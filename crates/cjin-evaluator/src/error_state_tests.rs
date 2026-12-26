use super::error_state;
use std::io::{Error, ErrorKind};

#[test]
fn error_state_names_a_path_not_found_or_under_a_file_absent_and_any_other_error_unreadable() {
    for (kind, expected) in [
        (ErrorKind::NotFound, "-"),
        (ErrorKind::NotADirectory, "-"),
        (ErrorKind::PermissionDenied, "unreadable:"),
        (ErrorKind::InvalidData, "unreadable:"),
        (ErrorKind::InvalidFilename, "unreadable:"),
    ] {
        assert_eq!(error_state(&Error::from(kind)), expected, "{kind:?}");
    }
}
