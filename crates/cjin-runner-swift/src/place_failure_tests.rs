use super::*;
use std::{io, path::PathBuf};

#[test]
fn place_failure_selects_the_removal_failure_or_walk_error() {
    use io::ErrorKind::{Other, PermissionDenied};

    let cases = [
        ("neither", None, None, None),
        ("walk", None, Some(("/t/arch/deep", PermissionDenied, "denied")),
            Some(("/t/arch/deep", PermissionDenied, "denied"))),
        ("removal", Some(("/t/out/cache", Other, "remove failed")), None,
            Some(("/t/out/cache", Other, "remove failed"))),
        ("both", Some(("/t/out/cache", Other, "remove failed")),
            Some(("/t/arch/deep", PermissionDenied, "denied")),
            Some(("/t/out/cache", Other, "remove failed"))),
    ];

    for (name, failed, walked, expected) in cases {
        let error = |(path, kind, message)| (PathBuf::from(path), io::Error::new(kind, message));
        let actual = place_failure(failed.map(error), walked.map_or(Ok(()), |e| Err(error(e))))
            .map(|(path, error)| (path, error.kind(), error.to_string()));
        let expected = expected.map(|(path, kind, message)| (PathBuf::from(path), kind, message.to_string()));
        assert_eq!(actual, expected, "case: {name}");
    }
}
