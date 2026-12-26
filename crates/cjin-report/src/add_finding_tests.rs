// codechi:test zut
use crate::Report;

macro_rules! rows {
    ($($name:ident: $before:expr, $line:expr, $after:expr;)*) => {
        $(#[test]
        fn $name() {
            let mut report = Report { findings: $before.iter().map(|s| String::from(*s)).collect(), ..Report::default() };
            report.add_finding(String::from($line));
            assert_eq!(report.findings, $after);
        })*
    };
}

rows! {
    new_line_is_appended: ["first"], "second", ["first", "second"];
    duplicate_is_not_appended: ["first", "second"], "first", ["first", "second"];
    existing_order_is_kept: ["first", "second"], "third", ["first", "second", "third"];
}
