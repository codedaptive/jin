// codechi:test zut
use std::io::{Error, ErrorKind};
use std::path::Path;

use crate::probe_error::probe_error;
use crate::Took;

#[test]
fn classifies_probe_errors() {
    let path = Path::new("some/folder");
    for (label, kind, expected) in [
        ("not found", ErrorKind::NotFound, Ok(())),
        ("not a directory", ErrorKind::NotADirectory, Ok(())),
        (
            "permission denied",
            ErrorKind::PermissionDenied,
            Err((path.to_path_buf(), Took::ProbeFailed(ErrorKind::PermissionDenied))),
        ),
    ] {
        assert_eq!(
            probe_error(path, &Error::from(kind)).map_err(|d| (d.path, d.took)),
            expected,
            "{label}"
        );
    }
}

#[cfg(windows)]
#[test]
fn invalid_windows_path_is_absent() {
    assert_eq!(
        probe_error(Path::new("some/folder"), &Error::from_raw_os_error(123))
            .map_err(|d| (d.path, d.took)),
        Ok(()),
        "Windows invalid path"
    );
}
