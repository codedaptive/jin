// codechi:test zut
use crate::bound_call_line::bound_call_line;
use cjin_report::{Report, StopKind};
use std::collections::BTreeSet;

#[test]
fn bound_call_line_names_the_work_left_unless_already_said() {
    let node = "a/test_one.py::test_cut".to_string();
    let case = cjin_cases::TestCase { id: format!("py:{node}"), runner: "py".into(), kind: cjin_cases::TestKind::Pytest { node } };
    let pending = vec![(case, vec!["the bound passed".to_string()])];
    let roots = |names: &[&str]| names.iter().map(|name| name.to_string()).collect::<Vec<_>>();
    let told = "Jin was told to stop; placement stopped.";
    for (label, report, unlisted, expected, last_finding) in [
        ("pending work names the tests left", Report { pending: pending.clone(), ..Report::default() }, roots(&[]),
            Some("the bound passed; tests left: py:a/test_one.py::test_cut (1)."), None),
        ("roots only names the roots not listed", Report::default(), roots(&["py:b"]),
            Some("the bound passed; roots not listed: py:b."), None),
        ("tests left plus roots names both", Report { pending: pending.clone(), ..Report::default() }, roots(&["py:b", "py:top"]),
            Some("the bound passed; tests left: py:a/test_one.py::test_cut (1); roots not listed: py:b, py:top."), None),
        ("nothing pending and no root writes nothing", Report::default(), roots(&[]), None, None),
        ("an existing stop line is kept and the bound line goes to findings",
            Report { pending: pending.clone(), stop_line: Some(told.into()), ..Report::default() }, roots(&["py:b"]), Some(told),
            Some("the bound passed; tests left: py:a/test_one.py::test_cut (1); roots not listed: py:b.")),
        ("a bound line already in findings writes nothing",
            Report { findings: vec!["the bound passed; earlier.".into()], stop_kind: BTreeSet::from([StopKind::Bound]), ..Report::default() },
            roots(&["py:b"]), None, Some("the bound passed; earlier.")),
        ("a bound line already in the refusal writes nothing",
            Report { pending, refusal: Some("the bound passed; earlier.".into()), stop_kind: BTreeSet::from([StopKind::Bound]), ..Report::default() },
            roots(&["py:b"]), None, None),
        ("a finding worded like the bound line with no bound stop is not the call's",
            Report { findings: vec!["the bound passed; earlier.".into()], ..Report::default() }, roots(&["py:b"]),
            Some("the bound passed; roots not listed: py:b."), Some("the bound passed; earlier.")),
    ] {
        let mut report = report;
        bound_call_line(&mut report, 1, &unlisted);
        assert_eq!(report.stop_line.as_deref(), expected, "{label}");
        assert_eq!(report.findings.last().map(String::as_str), last_finding, "{label}");
    }
}

#[test]
fn bound_call_line_records_roots_and_distinct_pending_tests() {
    let case = |node: &str| cjin_cases::TestCase {
        id: format!("py:{node}"), runner: "py".into(), kind: cjin_cases::TestKind::Pytest { node: node.into() },
    };
    let mut report = Report { pending: vec![
        (case("a/test_one.py::test_one"), vec![]),
        (case("a/test_one.py::test_one"), vec![]),
        (case("a/test_two.py::test_two"), vec![]),
    ], ..Report::default() };
    bound_call_line(&mut report, 1, &["py:a".into(), "rs:a".into()]);
    assert_eq!(report.bound_left, cjin_report::BoundLeft {
        roots: vec!["py:a".into(), "rs:a".into()],
        tests: vec!["py:a/test_one.py::test_one".into(), "py:a/test_two.py::test_two".into()],
    });
}
