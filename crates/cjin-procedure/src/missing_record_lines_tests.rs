// codechi:test zut
use super::{missing_record_lines, Failure, Unread};

#[test]
fn only_a_missing_tests_records_are_named_one_line_each() {
    for (case, failed, expected) in [
        ("test missing", vec![("other", "fail"), ("t", "unreadable")], vec![
            "zone:a: a stored record cannot be read (A; B); it is missing, so zone:a is not proven.",
            "zone:a: a stored record cannot be read (C); it is missing, so zone:a is not proven.",
        ]),
        ("test failed", vec![("t", "fail")], vec![]),
        ("another test missing", vec![("other", "unreadable")], vec![]),
    ] {
        let failed: Vec<_> = failed.into_iter()
            .map(|(test, outcome)| (test.to_string(), Failure { outcome: outcome.into(), holds: false })).collect();
        let unread = [Unread { test: "t".into(), records: vec![vec!["A".into(), "B".into()], vec!["C".into()]] }];
        assert_eq!(missing_record_lines("zone:a", &failed, &unread), expected, "{case}");
    }
}
