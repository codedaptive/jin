use std::io::{self, ErrorKind};
use std::path::Path;

use crate::{note_removal, take_removals};

#[test]
fn take_removals_gives_each_failed_removal_once_in_order() {
    let a = "/nonexistent-take-removals/a";
    let b = "/nonexistent-take-removals/b";
    let denied = Some((ErrorKind::PermissionDenied, "denied"));
    let busy = Some((ErrorKind::Other, "busy"));
    let rows: [(&str, &[(&str, Option<(ErrorKind, &str)>)], &[&str]); 4] = [
        ("a removal that worked", &[(a, None)], &[]),
        ("a folder already gone", &[(a, Some((ErrorKind::NotFound, "gone")))], &[]),
        (
            "one path twice and another",
            &[(b, busy), (a, denied), (b, busy)],
            &[
                "could not remove /nonexistent-take-removals/a: denied",
                "could not remove /nonexistent-take-removals/b: busy",
            ],
        ),
        ("a second take", &[], &[]),
    ];
    for (row, noted, expected) in rows {
        for (path, reason) in noted {
            note_removal(Path::new(path), reason.map_or(Ok(()), |(kind, reason)| Err(io::Error::new(kind, reason))));
        }
        assert_eq!(take_removals(), expected, "{row}");
    }
}
