use std::io::{self, ErrorKind};

use super::StageLogError;

#[test]
fn a_tagged_error_keeps_the_kind_and_text_and_names_its_side() {
    let rows: [(&str, StageLogError, ErrorKind, &str, &str); 3] = [
        (
            "source",
            StageLogError::Source(io::Error::new(ErrorKind::PermissionDenied, "no reading here")),
            ErrorKind::PermissionDenied,
            "no reading here",
            "Source",
        ),
        (
            "store",
            StageLogError::Store(io::Error::new(ErrorKind::StorageFull, "disk full")),
            ErrorKind::StorageFull,
            "disk full",
            "Store",
        ),
        (
            "store, kind only",
            StageLogError::Store(io::Error::from(ErrorKind::NotADirectory)),
            ErrorKind::NotADirectory,
            "not a directory",
            "Store",
        ),
    ];
    let failures: Vec<String> = rows
        .into_iter()
        .flat_map(|(case, tagged, kind, text, side)| {
            let error = tagged.into_io_error();
            let named = match error.get_ref().and_then(|inner| inner.downcast_ref::<StageLogError>()) {
                Some(StageLogError::Source(_)) => "Source",
                Some(StageLogError::Store(_)) => "Store",
                None => "none",
            };
            [("kind", error.kind() == kind), ("text", error.to_string() == text), ("side", named == side)]
                .into_iter()
                .filter(|(_, held)| !held)
                .map(move |(what, _)| format!("{case}: {what}"))
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(failures.is_empty(), "{failures:?}");
}
