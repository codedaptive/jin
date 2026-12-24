use super::error_state;
use std::io::{Error, ErrorKind};

#[test]
fn error_state_names_a_denied_path_unreadable_and_any_other_error_absent() {
    for (kind, expected) in [
        (ErrorKind::PermissionDenied, "unreadable:"),
        (ErrorKind::NotFound, "-"),
        (ErrorKind::InvalidData, "-"),
    ] {
        assert_eq!(error_state(&Error::from(kind)), expected, "{kind:?}");
    }
}
