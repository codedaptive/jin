// codechi:test zut
use super::listing_failed_line::listing_failed_line;

#[test]
fn listing_failed_line_names_the_root_before_its_bounded_reason() {
    let long = (1..=60).map(|n| format!("line{n}")).collect::<Vec<_>>().join("\n");
    let shown = (11..=60).map(|n| format!("line{n}")).collect::<Vec<_>>().join("\n");
    let rows = [
        ("short reason", "cargo", "rs:crates/a", "rs:crates/a: error: could not compile `a`".to_owned(),
            "the cargo runner's listing failed: rs:crates/a: error: could not compile `a`".to_owned()),
        ("reason over 50 lines keeps the root", "cargo", "rs:crates/a", format!("rs:crates/a: {long}"),
            format!("the cargo runner's listing failed: rs:crates/a: 10 earlier lines (61 bytes) not shown\n{shown}")),
        ("reason without its label", "pytest", "py:tests", "not installed".to_owned(),
            "the pytest runner's listing failed: py:tests: not installed".to_owned()),
    ];
    for (case, kind, source, why, want) in rows {
        assert_eq!(listing_failed_line(kind, source, &why), want, "{case}");
    }
}
