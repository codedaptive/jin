use super::cargo_path;
use std::io::{Error, ErrorKind};
use std::path::Path;

#[test]
fn missing_and_unreadable_are_distinct() {
    let path = Path::new("pkg/blocked/input.rs");
    let error = cargo_path(path, |_, missing| {
        for (kind, expected) in [
            (ErrorKind::NotFound, true), (ErrorKind::NotADirectory, true),
            (ErrorKind::PermissionDenied, false), (ErrorKind::InvalidData, false),
        ] {
            assert_eq!(missing(&Error::from(kind)), expected, "{kind:?}");
        }
        assert_eq!(missing(&Error::from_raw_os_error(123)), cfg!(windows));
        Err(ErrorKind::PermissionDenied.into())
    }).unwrap_err();
    assert!(error.contains("pkg/blocked/input.rs"));
    assert!(error.contains(&Error::from(ErrorKind::PermissionDenied).to_string()));
}
