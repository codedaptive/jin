use super::*;
use Reason::{Exit, Reported, Unclear};

#[test]
fn split_reasons() {
    let cases = ["one", "two"].map(|node| TestCase {
        id: format!("pytest:{node}"), runner: "pytest".into(), kind: TestKind::Pytest { node: node.into() },
    });
    for (count, reports, code, outcome, stop, expected) in [
        (2, vec!["skipped", "pass"], 0, "pass", None, vec![Some(Reported), Some(Reported)]),
        (1, vec!["skipped"], 0, "pass", None, vec![Some(Reported)]),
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
        let actual: Vec<_> = match split(&cases.each_ref()[..count], entries, Some(code), run, stop) {
            Ok(runs) => {
                if reports == ["skipped", "pass"] || reports == ["skipped"] {
                    assert_eq!(runs.iter().map(|r| r.outcome.as_str()).collect::<Vec<_>>(), reports);
                }
                runs.into_iter().map(|test| test.reason).collect()
            }
            Err(RunError::Partial(kept)) => kept.into_iter().map(|test| test.and_then(|t| t.reason)).collect(),
            Err(RunError::Unknown { reason, .. }) => vec![Some(reason)],
            Err(error) => panic!("{error:?}"),
        };
        assert_eq!(actual, expected, "{reports:?} {outcome} {stop:?}");
    }
    let run = TestRun {
        leftovers: vec![], input_gap: 0, outcome: "fail".into(), reason: Some(Exit(1)), why: String::new(),
        output: String::new(), duration_ms: 10, rows: vec![], group: None,
    };
    let entries = [("one", "skipped"), ("two", "pass")].into_iter()
        .map(|(node, said)| (node.into(), (said.into(), String::new(), 1, BTreeSet::new()))).collect();
    let error = split(&cases.each_ref(), entries, Some(1), run, None).unwrap_err();
    assert!(format!("{error:?}").contains("unknown test"), "{error:?}");
}
