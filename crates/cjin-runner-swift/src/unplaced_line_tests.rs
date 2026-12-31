use super::*;
use std::{io, path::Path};

#[test]
fn unplaced_line_names_the_failure_and_any_failed_discard() {
    let reason = io::Error::new(io::ErrorKind::PermissionDenied, "denied");
    let discard_reason = io::Error::new(io::ErrorKind::Other, "busy");
    for (discard, expected) in [
        (None, "could not remove /cache/tmp/module: denied; no cache was placed for commit abc"),
        (
            Some((Path::new("/cache/tmp"), &discard_reason)),
            "could not remove /cache/tmp/module: denied; no cache was placed for commit abc; could not remove the copy it lets go either, /cache/tmp: busy",
        ),
    ] {
        assert_eq!(unplaced_line("abc", Path::new("/cache/tmp/module"), &reason, discard), expected, "{discard:?}");
    }
}
