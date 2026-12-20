// codechi:test zut
use super::fatal_listing_line::fatal_listing_line;

#[test]
fn fatal_listing_line_prints_the_message_not_the_source() {
    for (source, message, expected) in [
        (
            "py:tests",
            "1:could not build tests: error[E0425]",
            "a runner's listing failed: 1:could not build tests: error[E0425]",
        ),
        (
            "cargo:crates/widget",
            "4:runner could not start",
            "a runner's listing failed: 4:runner could not start",
        ),
    ] {
        let pair = (source.to_owned(), message.to_owned());
        let actual = fatal_listing_line(&pair);
        assert_eq!(actual, expected, "source: {source}");
        assert!(!actual.contains(source), "source: {source}, actual: {actual}");
    }
}
