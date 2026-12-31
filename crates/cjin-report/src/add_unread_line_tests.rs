// codechi:test zut
use crate::Report;

macro_rules! rows {
    ($($name:ident: $before:expr, $line:expr, $after:expr;)*) => {
        $(#[test]
        fn $name() {
            let mut report = Report { findings: $before.iter().map(|s| String::from(*s)).collect(), ..Report::default() };
            report.add_unread_line(String::from($line));
            assert_eq!(report.findings, $after);
        })*
    };
}

rows! {
    duplicate_line_is_appended: ["first"], "first", ["first", "first"];
    new_line_is_appended_in_order: ["first", "second"], "third", ["first", "second", "third"];
}
