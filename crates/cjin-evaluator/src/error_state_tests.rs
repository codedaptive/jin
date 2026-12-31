use super::error_state;
use std::io::{Error, ErrorKind};

#[test]
fn error_state_names_a_path_not_found_or_under_a_file_absent_and_any_other_error_unreadable() {
    let rows = [
        (ErrorKind::NotFound, "-"),
        (ErrorKind::NotADirectory, "-"),
        (ErrorKind::PermissionDenied, "unreadable:"),
        (ErrorKind::InvalidData, "unreadable:"),
        (ErrorKind::InvalidFilename, "unreadable:"),
    ]
    .map(|(kind, expected)| (Error::from(kind), expected));
    #[cfg(windows)]
    let rows = rows.into_iter().chain([
        (Error::from_raw_os_error(123), "-"),
        (Error::from_raw_os_error(206), "unreadable:"),
    ]);
    for (error, expected) in rows {
        assert_eq!(error_state(&error), expected, "{error:?}");
    }
}
