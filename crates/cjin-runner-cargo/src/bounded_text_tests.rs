// codechi:test zut
use super::bounded_text::bounded_text;

#[test]
fn bounded_text_keeps_the_last_whole_lines_that_fit() {
    let fifty = "keep\n".repeat(50);
    let suffix = "x".repeat(16_383);
    let mut failures = Vec::new();
    for (case, text, expected) in [
        ("short", "one\r\ntwo".to_owned(), "one\r\ntwo".to_owned()),
        (
            "51 lines",
            format!("first\n{fifty}"),
            format!("1 earlier lines (6 bytes) not shown\n{fifty}"),
        ),
        (
            "whole lines at the byte limit",
            format!("old\n{suffix}"),
            format!("1 earlier lines (4 bytes) not shown\n{suffix}"),
        ),
        (
            "partial last line at a character boundary",
            format!("é{suffix}"),
            format!("1 earlier lines (2 bytes) not shown\n{suffix}"),
        ),
        (
            "thousands separators",
            format!("{}{fifty}", "x\n".repeat(1_150)),
            format!("1,150 earlier lines (2,300 bytes) not shown\n{fifty}"),
        ),
    ] {
        if bounded_text(&text) != expected {
            failures.push(case);
        }
    }
    assert!(failures.is_empty(), "failed cases: {failures:?}");
}
