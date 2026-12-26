// codechi:test zut
use super::{unread_line, Unread};

#[test]
fn a_tests_reasons_are_named_once_newest_first() {
    for (case, newest, records, expected) in [
        ("two records", None, vec![vec!["Y"], vec!["X"]], "t: result Jin cannot read (Y; X)"),
        ("a reason two records share", None, vec![vec!["Y"], vec!["X"], vec!["Y"]], "t: result Jin cannot read (Y; X)"),
        ("a two-reason record", None, vec![vec!["B", "C"], vec!["A"]], "t: result Jin cannot read (B; C; A)"),
        ("newest only", Some("its inputs cannot be read"), vec![], "t: result Jin cannot read (its inputs cannot be read)"),
        ("newest before a record", Some("its inputs cannot be read"), vec![vec!["A"]],
            "t: result Jin cannot read (its inputs cannot be read; A)"),
        ("newest with an older record's reason", Some("A"), vec![vec!["B"], vec!["A"]], "t: result Jin cannot read (A; B)"),
    ] {
        let unread = Unread {
            test: "t".into(), newest: newest.map(String::from),
            records: records.into_iter().map(|reasons: Vec<&str>| reasons.into_iter().map(String::from).collect()).collect(),
        };
        assert_eq!(unread_line(&unread), expected, "{case}");
    }
}
