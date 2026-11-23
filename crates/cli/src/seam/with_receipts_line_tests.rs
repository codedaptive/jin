use super::with_receipts_line::with_receipts_line;

#[test]
fn with_receipts_line_adds_the_line_unless_one_equals_it() {
    // the .gitattributes text, then the text tn writes (None: the line is there, nothing to write).
    let rows: [(Option<&str>, Option<&str>); 9] = [
        (None, Some("validation/tensile/** -diff\n")),
        (Some(""), Some("validation/tensile/** -diff\n")),
        (Some("*.png binary"), Some("*.png binary\nvalidation/tensile/** -diff\n")),
        (Some("*.png binary\n"), Some("*.png binary\nvalidation/tensile/** -diff\n")),
        (Some("*.png binary\nvalidation/tensile/** -diff\n"), None),
        (Some("validation/tensile/** -diff"), None),
        (Some("*.png binary\r\nvalidation/tensile/** -diff\r\n"), None),
        (
            Some("validation/tensile/** -diff -merge\n"),
            Some("validation/tensile/** -diff -merge\nvalidation/tensile/** -diff\n"),
        ),
        (Some(" validation/tensile/** -diff\n"), Some(" validation/tensile/** -diff\nvalidation/tensile/** -diff\n")),
    ];
    for (text, want) in rows {
        assert_eq!(with_receipts_line(text).as_deref(), want, "text {text:?}");
    }
}
