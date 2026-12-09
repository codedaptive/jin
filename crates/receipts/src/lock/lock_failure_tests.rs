use std::io::{self, ErrorKind};

use super::LockFailure;

#[test]
fn each_failure_gives_back_its_error_unchanged() {
    let rows = [
        (
            "folder",
            LockFailure::Folder(io::Error::new(ErrorKind::PermissionDenied, "denied")),
            ErrorKind::PermissionDenied,
            "denied",
        ),
        (
            "check",
            LockFailure::Check(io::Error::new(ErrorKind::NotFound, "no such folder")),
            ErrorKind::NotFound,
            "no such folder",
        ),
    ];
    for (name, failure, kind, message) in rows {
        let error = io::Error::from(failure);
        assert_eq!(error.kind(), kind, "{name}");
        assert_eq!(error.to_string(), message, "{name}");
    }
}
