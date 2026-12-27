use std::io::{self, ErrorKind};
use std::path::Path;

use crate::{note_line, note_removal, take_removals};

#[test]
fn take_removals_gives_each_failed_removal_once_in_order() {
    let a = "/nonexistent-take-removals/a";
    let b = "/nonexistent-take-removals/b";
    let denied = Some((ErrorKind::PermissionDenied, "denied"));
    let busy = Some((ErrorKind::Other, "busy"));
    let rows: [(&str, &[(&str, Option<(ErrorKind, &str)>)], &[&str]); 6] = [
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
        (
            "a verbatim line sorted among removals",
            &[(b, busy), (a, denied)],
            &[
                "could not remove /nonexistent-take-removals/a: denied",
                "could not remove /nonexistent-take-removals/aa: custom reason; no cache was placed",
                "could not remove /nonexistent-take-removals/b: busy",
            ],
        ),
        ("a second take after a verbatim line", &[], &[]),
    ];
    for (row, noted, expected) in rows {
        if row == "a verbatim line sorted among removals" {
            for _ in 0..2 {
                note_line("could not remove /nonexistent-take-removals/aa: custom reason; no cache was placed".into());
            }
        }
        for (path, reason) in noted {
            note_removal(Path::new(path), reason.map_or(Ok(()), |(kind, reason)| Err(io::Error::new(kind, reason))));
        }
        assert_eq!(take_removals(), expected, "{row}");
    }
}
