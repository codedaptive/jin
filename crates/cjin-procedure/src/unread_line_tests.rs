// codechi:test zut
use super::{unread_line, Unread};

#[test]
fn a_tests_reasons_are_named_once_newest_first() {
    for (case, records, expected) in [
        ("two records", vec![vec!["Y"], vec!["X"]], "t: result Jin cannot read (Y; X)"),
        ("a reason two records share", vec![vec!["Y"], vec!["X"], vec!["Y"]], "t: result Jin cannot read (Y; X)"),
        ("a two-reason record", vec![vec!["B", "C"], vec!["A"]], "t: result Jin cannot read (B; C; A)"),
    ] {
        let unread = Unread {
            test: "t".into(),
            records: records.into_iter().map(|reasons: Vec<&str>| reasons.into_iter().map(String::from).collect()).collect(),
        };
        assert_eq!(unread_line(&unread), expected, "{case}");
    }
}
