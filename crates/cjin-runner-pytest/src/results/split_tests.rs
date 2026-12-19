use super::*;
use Reason::{Exit, Reported, Unclear};

#[test]
fn split_reasons() {
    let cases = ["one", "two"].map(|node| TestCase {
        id: format!("pytest:{node}"), runner: "pytest".into(), kind: TestKind::Pytest { node: node.into() },
    });
    for (count, reports, code, outcome, stop, expected) in [
        (2, vec!["fail", "pass"], 1, "fail", None, vec![Some(Reported), Some(Reported)]),
        (1, vec![], 1, "fail", None, vec![Some(Exit(1))]),
        (1, vec![], 0, "pass", None, vec![Some(Unclear)]),
        (1, vec![], 3, "error", None, vec![Some(Exit(3))]),
        (1, vec!["pass"], 1, "fail", None, vec![Some(Unclear)]),
        (2, vec!["pass"], 1, "error", Some("quiet"), vec![Some(Reported), None]),
        (1, vec!["fail"], 1, "fail", None, vec![Some(Reported)]),
        (1, vec!["pass"], 3, "error", None, vec![Some(Unclear)]),
    ] {
        let run = TestRun {
            leftovers: vec![], input_gap: 0, outcome: outcome.into(), reason: Some(Exit(code)), why: String::new(),
            output: String::new(), duration_ms: 10, rows: vec![], group: None,
        };
        let entries = ["one", "two"].into_iter().zip(&reports).map(|(node, said)| {
            (node.into(), ((*said).into(), String::new(), 1, BTreeSet::new()))
        }).collect();
        let actual: Vec<_> = match split(&cases.each_ref()[..count], entries, Some(code), run, stop, false) {
            Ok(runs) => runs.into_iter().map(|test| test.reason).collect(),
            Err(RunError::Partial(kept)) => kept.into_iter().map(|test| test.and_then(|t| t.reason)).collect(),
            Err(RunError::Unknown { reason, .. }) => vec![Some(reason)],
            Err(error) => panic!("{error:?}"),
        };
        assert_eq!(actual, expected, "{reports:?} {outcome} {stop:?}");
    }
}

#[test]
fn split_keeps_a_single_pass_without_reports_only_for_unread_scans() {
    let case = TestCase {
        id: "p:test".into(), runner: "p".into(), kind: TestKind::Pytest { node: "test".into() },
    };
    for (unread, expected) in [
        (true, Ok(vec!["pass".to_owned()])),
        (false, Err(RunError::no_result("p:test", Unclear))),
    ] {
        let run = TestRun {
            reason: None, outcome: "pass".into(), output: String::new(), why: String::new(), duration_ms: 1,
            input_gap: 0, leftovers: vec![], rows: vec![], group: None,
        };
        let result = split(&[&case], Reports::new(), Some(0), run, None, unread);
        assert_eq!(result.map(|runs| runs.into_iter().map(|r| r.outcome).collect::<Vec<_>>()), expected, "unread={unread}");
    }
}

#[test]
fn split_stores_a_reported_skip_as_skipped() {
    let case = TestCase {
        id: "p:test".into(), runner: "p".into(), kind: TestKind::Pytest { node: "test".into() },
    };
    for (ran, code) in [("error", 1), ("pass", 0)] {
        let run = TestRun {
            reason: Some(Exit(code)), outcome: ran.into(), output: String::new(), why: "file run failed".into(),
            duration_ms: 1, input_gap: 0, leftovers: vec![], rows: vec![], group: None,
        };
        let mut reports = Reports::new();
        reports.insert("test".into(), ("skipped".into(), String::new(), 1, BTreeSet::new()));
        let runs = split(&[&case], reports, Some(code), run, None, false).unwrap();
        let actual: Vec<_> = runs.iter().map(|r| (r.outcome.as_str(), r.reason.clone(), r.why.as_str())).collect();
        assert_eq!(actual, [("skipped", Some(Reported), "")], "{ran}");
    }
}
