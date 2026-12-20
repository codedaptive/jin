// codechi:test zut
use crate::ran_left_out::ran_left_out;
use cjin_cases::{TestCase, TestKind};
use cjin_report::Report;
use std::collections::BTreeSet;

#[test]
fn names_each_test_launch_left_out_and_returns_read_paths() {
    let case = |node: &str| TestCase { id: format!("py:{node}"), runner: "py".into(), kind: TestKind::Pytest { node: node.into() } };
    for (label, read, named, taken) in [
        ("nothing read a left-out path", vec![], vec![], vec![]),
        (
            "two tests read the same path",
            vec![(case("mapped::one"), "away"), (case("b::two"), "away")],
            vec![("py:mapped::one", "away"), ("py:b::two", "away")],
            vec!["away"],
        ),
        (
            "two file runs, each with its own path",
            vec![(case("b::two"), "gone/x"), (case("c::three"), "gone/y")],
            vec![("py:b::two", "gone/x"), ("py:c::three", "gone/y")],
            vec!["gone/x", "gone/y"],
        ),
    ] {
        let mut report = Report::default();
        let read: Vec<(TestCase, String)> = read.into_iter().map(|(c, p): (TestCase, &str)| (c, p.to_string())).collect();
        let got = ran_left_out(&mut report, &read);
        let named: Vec<(String, String)> = named.into_iter().map(|(t, p): (&str, &str)| (t.into(), p.into())).collect();
        assert_eq!(report.left_out, named, "{label}");
        assert_eq!(got, taken.into_iter().map(String::from).collect::<BTreeSet<_>>(), "{label}");
        assert!(report.ran.is_empty(), "{label}");
    }
}
