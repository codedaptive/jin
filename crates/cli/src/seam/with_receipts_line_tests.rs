use super::with_receipts_line::with_receipts_line;
use super::GitattributesLine::{Added, Replaced};

#[test]
fn with_receipts_line_replaces_the_old_line_or_adds_the_new_one() {
    // the .gitattributes text, then the text ccjin writes and what it did (None: the line is there, nothing to write).
    let rows: [(Option<&str>, Option<(&str, _)>); 15] = [
        (None, Some(("validation/jin/** -diff merge=binary\n", Added))),
        (Some(""), Some(("validation/jin/** -diff merge=binary\n", Added))),
        (Some("*.png binary"), Some(("*.png binary\nvalidation/jin/** -diff merge=binary\n", Added))),
        (Some("*.png binary\n"), Some(("*.png binary\nvalidation/jin/** -diff merge=binary\n", Added))),
        (Some("validation/jin/** -diff\n"), Some(("validation/jin/** -diff merge=binary\n", Replaced))),
        (Some("validation/jin/** -diff"), Some(("validation/jin/** -diff merge=binary", Replaced))),
        (
            Some("*.png binary\r\nvalidation/jin/** -diff\r\n*.jpg binary\r\n"),
            Some(("*.png binary\r\nvalidation/jin/** -diff merge=binary\r\n*.jpg binary\r\n", Replaced)),
        ),
        (
            Some("before text\nvalidation/jin/** -diff\nafter text\n"),
            Some(("before text\nvalidation/jin/** -diff merge=binary\nafter text\n", Replaced)),
        ),
        (
            Some("validation/jin/** -diff\nvalidation/jin/** -diff\n"),
            Some(("validation/jin/** -diff merge=binary\nvalidation/jin/** -diff\n", Replaced)),
        ),
        (Some("*.png binary\nvalidation/jin/** -diff merge=binary\n"), None),
        (Some("validation/jin/** -diff merge=binary"), None),
        (Some("*.png binary\r\nvalidation/jin/** -diff merge=binary\r\n"), None),
        (Some("validation/jin/** -diff\nvalidation/jin/** -diff merge=binary\n"), None),
        (
            Some("validation/jin/** -diff -merge\n"),
            Some(("validation/jin/** -diff -merge\nvalidation/jin/** -diff merge=binary\n", Added)),
        ),
        (
            Some(" validation/jin/** -diff\n"),
            Some((" validation/jin/** -diff\nvalidation/jin/** -diff merge=binary\n", Added)),
        ),
    ];
    for (text, want) in rows {
        let got = with_receipts_line(text);
        assert_eq!(got.as_ref().map(|(text, line)| (text.as_str(), *line)), want, "text {text:?}");
    }
}
