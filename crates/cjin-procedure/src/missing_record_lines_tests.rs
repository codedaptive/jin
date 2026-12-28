// codechi:test zut
use super::{missing_record_lines, Failure, Unread};

#[test]
fn only_a_missing_tests_records_are_named_one_line_each() {
    for (case, failed, records, expected) in [
        ("test missing", vec![("other", "fail"), ("t", "unreadable")], vec![vec!["A", "B"], vec!["C"]], vec![
            "zone:a: a stored record cannot be read (A; B); it is missing, so zone:a is not proven.",
            "zone:a: a stored record cannot be read (C); it is missing, so zone:a is not proven.",
        ]),
        ("equal reasons on two records", vec![("t", "unreadable")], vec![vec!["A"], vec!["A"]], vec![
            "zone:a: a stored record cannot be read (A); it is missing, so zone:a is not proven.",
            "zone:a: a stored record cannot be read (A); it is missing, so zone:a is not proven.",
        ]),
        ("test failed", vec![("t", "fail")], vec![vec!["A", "B"], vec!["C"]], vec![]),
        ("another test missing", vec![("other", "unreadable")], vec![vec!["A", "B"], vec!["C"]], vec![]),
    ] {
        let failed: Vec<_> = failed.into_iter()
            .map(|(test, outcome)| (test.to_string(), Failure { outcome: outcome.into(), holds: false, result_id: None })).collect();
        let unread = [Unread { test: "t".into(), records: records.into_iter().map(|reasons| reasons.into_iter().map(String::from).collect()).collect() }];
        assert_eq!(missing_record_lines("zone:a", &failed, &unread), expected, "{case}");
    }
}
