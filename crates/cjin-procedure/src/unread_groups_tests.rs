// codechi:test zut
use super::Unread;

#[test]
fn the_newest_reason_is_its_own_group_before_the_records() {
    for (case, newest, records, expected) in [
        ("newest and records", Some("N"), vec![vec!["A", "B"], vec!["C"]], vec![vec!["N"], vec!["A", "B"], vec!["C"]]),
        ("newest only", Some("N"), vec![], vec![vec!["N"]]),
        ("records only", None, vec![vec!["B"], vec!["A"]], vec![vec!["B"], vec!["A"]]),
    ] {
        let unread = Unread {
            test: "t".into(), newest: newest.map(String::from),
            records: records.into_iter().map(|reasons: Vec<&str>| reasons.into_iter().map(String::from).collect()).collect(),
        };
        assert_eq!(unread.groups(), expected, "{case}");
    }
}
