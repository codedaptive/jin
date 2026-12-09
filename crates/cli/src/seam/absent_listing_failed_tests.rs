use super::absent_listing_failed::absent_listing_failed;
use runners::{ReadError, ReadErrorKind};

#[test]
fn absent_listing_failed_tells_the_listing_from_other_read_errors() {
    let rows: [(&str, ReadErrorKind, &str, bool); 3] = [
        (
            "the absent-path listing's error",
            ReadErrorKind::AbsentListing,
            "could not tell which paths are absent from the folder: jj could not run: jj: not found",
            true,
        ),
        ("another step's error", ReadErrorKind::Other, "could not list the folder's files: git failed", false),
        (
            "another step's error with the listing's text",
            ReadErrorKind::Other,
            "could not tell which paths are absent from the folder: git failed",
            false,
        ),
    ];
    for (name, kind, text, expected) in rows {
        assert_eq!(absent_listing_failed(&ReadError { kind, text: text.into() }), expected, "{name}");
    }
}
