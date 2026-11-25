use super::with_receipts_line::with_receipts_line;

#[test]
fn with_receipts_line_adds_the_line_unless_one_equals_it() {
    // the .gitattributes text, then the text ccjin writes (None: the line is there, nothing to write).
    let rows: [(Option<&str>, Option<&str>); 9] = [
        (None, Some("validation/jin/** -diff\n")),
        (Some(""), Some("validation/jin/** -diff\n")),
        (Some("*.png binary"), Some("*.png binary\nvalidation/jin/** -diff\n")),
        (Some("*.png binary\n"), Some("*.png binary\nvalidation/jin/** -diff\n")),
        (Some("*.png binary\nvalidation/jin/** -diff\n"), None),
        (Some("validation/jin/** -diff"), None),
        (Some("*.png binary\r\nvalidation/jin/** -diff\r\n"), None),
        (
            Some("validation/jin/** -diff -merge\n"),
            Some("validation/jin/** -diff -merge\nvalidation/jin/** -diff\n"),
        ),
        (Some(" validation/jin/** -diff\n"), Some(" validation/jin/** -diff\nvalidation/jin/** -diff\n")),
    ];
    for (text, want) in rows {
        assert_eq!(with_receipts_line(text).as_deref(), want, "text {text:?}");
    }
}
