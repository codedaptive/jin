use super::*;

#[test]
fn error_why_by_output() {
    for (output, expected) in [
        ("    setup\nE   fixture missing   \n    details", "fixture missing"),
        ("E   first\nE\tlast", "last"),
        ("E   earlier\nE\nE   ", "earlier"),
        ("", "pytest reported an error; see the output"),
        ("Error: x", "pytest reported an error; see the output"),
    ] {
        assert_eq!(error_why(output), expected, "{output:?}");
    }
}
