// codechi:test zut
use crate::Report;

#[test]
fn keep_first_unkept_line() {
    for (label, prior, lines, expected) in [
        ("one call", None, &["first"][..], Some("first")),
        ("two calls", None, &["first", "second"][..], Some("first")),
        ("already set", Some("earlier"), &["later"][..], Some("earlier")),
    ] {
        let mut report = Report { unkept_line: prior.map(String::from), ..Report::default() };
        for line in lines {
            report.keep_first_unkept_line(line);
        }
        assert_eq!(report.unkept_line.as_deref(), expected, "{label}");
    }
}
