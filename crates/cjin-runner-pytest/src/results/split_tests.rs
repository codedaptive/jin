use super::*;
use cjin_rows::Reason::{self, Exit, Reported, Unclear};

#[test]
fn split_reasons() {
    let cases = ["one", "two"].map(|node| TestCase {
        id: format!("pytest:{node}"), runner: "pytest".into(), kind: TestKind::Pytest { node: node.into() },
    });
    for (count, reports, code, reason, outcome, stop, expected) in [
        (2, vec!["skipped", "pass"], Some(0), Exit(0), "pass", None, vec![Some(Reported), Some(Reported)]),
        (1, vec!["skipped"], Some(0), Reported, "pass", None, vec![Some(Reported)]),
        (2, vec!["fail", "pass"], Some(1), Reported, "fail", None, vec![Some(Reported), Some(Reported)]),
        (1, vec![], Some(1), Reported, "fail", None, vec![Some(Exit(1))]),
        (1, vec![], Some(0), Reported, "pass", None, vec![Some(Unclear)]),
        (1, vec![], Some(3), Exit(3), "error", None, vec![Some(Exit(3))]),
        (1, vec![], Some(3), Unclear, "error", None, vec![Some(Exit(3))]),
        #[cfg(unix)]
        (1, vec![], None, run_reason(false, None, Some(9), false), "error", None, vec![Some(Reason::Signal("SIGKILL".into()))]),
        (1, vec![], None, Reason::Limit, "error", None, vec![Some(Reason::Limit)]),
        (1, vec!["pass"], Some(1), Reported, "fail", None, vec![Some(Unclear)]),
        (2, vec!["pass"], Some(1), Exit(1), "error", Some("quiet"), vec![Some(Reported), None]),
        (1, vec!["fail"], Some(1), Reported, "fail", None, vec![Some(Reported)]),
        (1, vec!["pass"], Some(3), Exit(3), "error", None, vec![Some(Unclear)]),
    ] {
        let limit = reason == Reason::Limit;
        let run = TestRun {
            leftovers: vec![], input_gap: 0, outcome: outcome.into(), reason: Some(reason), why: "slow".into(),
            output: String::new(), duration_ms: 10, rows: vec![], group: None,
            untracked: Vec::new(),
        };
        let entries = ["one", "two"].into_iter().zip(&reports).map(|(node, said)| {
            (node.into(), ((*said).into(), String::new(), 1, BTreeSet::new()))
        }).collect();
        let result = split(&cases.each_ref()[..count], entries, code, run, stop);
        assert_eq!(matches!(&result, Err(RunError::Unknown { .. })), reports.is_empty() && !limit, "{code:?} {outcome}");
        if limit {
            assert!(matches!(&result, Ok(runs) if runs[0].outcome == "error" && runs[0].why == "slow"), "{result:?}");
        }
        let actual: Vec<_> = match result {
            Ok(runs) => {
                if reports == ["skipped", "pass"] {
                    assert_eq!(runs.iter().map(|r| r.outcome.as_str()).collect::<Vec<_>>(), ["skipped", "pass"]);
                }
                if reports == ["skipped"] {
                    assert!(runs[0].outcome == "skipped" && runs[0].why.is_empty(), "{runs:?}");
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
        untracked: Vec::new(),
    };
    let entries = [("one", "skipped"), ("two", "pass")].into_iter()
        .map(|(node, said)| (node.into(), (said.into(), String::new(), 1, BTreeSet::new()))).collect();
    let Err(RunError::Partial(kept)) = split(&cases.each_ref(), entries, Some(1), run, None) else { panic!("skip and pass, exit 1") };
    let actual: Vec<_> = kept.iter().flatten().map(|test| (test.outcome.as_str(), test.reason.clone())).collect();
    assert_eq!(actual, [("skipped", Some(Reported)), ("error", Some(Unclear))]);
}

#[test]
fn split_stores_a_reported_skip_as_skipped() {
    let case = TestCase {
        id: "p:test".into(), runner: "p".into(), kind: TestKind::Pytest { node: "test".into() },
    };
    for (ran, code) in [("error", 1), ("pass", 0)] {
        let run = TestRun {
            reason: Some(Exit(code)), outcome: ran.into(), output: String::new(), why: "file run failed".into(),
            duration_ms: 1, input_gap: 0, leftovers: vec![], rows: vec![], group: None, untracked: vec![],
        };
        let mut reports = Reports::new();
        reports.insert("test".into(), ("skipped".into(), String::new(), 1, BTreeSet::new()));
        let runs = split(&[&case], reports, Some(code), run, None).unwrap();
        let actual: Vec<_> = runs.iter().map(|r| (r.outcome.as_str(), r.reason.clone(), r.why.as_str())).collect();
        assert_eq!(actual, [("skipped", Some(Reported), "")], "{ran}");
    }
}

type Kept = Option<(String, Option<Reason>, String)>;

#[test]
fn split_keeps_a_pass_only_when_its_process_explains_the_exit() {
    let cases = ["one", "two"].map(|node| TestCase {
        id: format!("pytest:{node}"), runner: "pytest".into(), kind: TestKind::Pytest { node: node.into() },
    });
    let killed = Reason::Signal("SIGKILL".into());
    let kept = |outcome: &str, reason: Reason, why: &str| -> Kept { Some((outcome.into(), Some(reason), why.into())) };
    let by_kill = "pytest reported a pass for it, but its file's run ended by SIGKILL, a signal Jin did not send, which no test's report explains, so the run proves nothing";
    let by_exit_3 = "pytest reported a pass for it, but its file's run ended with exit 3, which no test's report explains, so the run proves nothing";
    for (label, count, reports, code, ran, stop, expected) in [
        ("a fail explains exit 1", 2, vec!["fail", "pass"], Some(1), ("fail", Exit(1)), None,
            ("ok", vec![kept("fail", Reported, ""), kept("pass", Reported, "")])),
        ("one pass, then a SIGKILL Jin did not send", 1, vec!["pass"], None, ("error", killed.clone()), None,
            ("ok", vec![kept("error", Unclear, "killed by SIGKILL")])),
        ("two passes, then a SIGKILL Jin did not send", 2, vec!["pass", "pass"], None, ("error", killed.clone()), None,
            ("partial", vec![kept("error", Unclear, by_kill), kept("error", Unclear, by_kill)])),
        ("a pass and no report, then a SIGKILL Jin did not send", 2, vec!["pass"], None, ("error", killed), None,
            ("partial", vec![kept("error", Unclear, by_kill), None])),
        ("a pass and a fail, exit 3", 2, vec!["pass", "fail"], Some(3), ("error", Exit(3)), None,
            ("partial", vec![kept("error", Unclear, by_exit_3), kept("fail", Reported, "")])),
        ("one whole pass, then Jin's deadline", 1, vec!["pass"], None, ("error", Reason::Limit), None,
            ("ok", vec![kept("pass", Reported, "")])),
        ("one whole pass of two, then Jin's deadline", 2, vec!["pass"], None, ("error", Reason::Limit), None,
            ("partial", vec![kept("pass", Reported, ""), None])),
        ("one whole pass of two, then Jin stopped it as hung", 2, vec!["pass"], None, ("error", Unclear), None,
            ("partial", vec![kept("pass", Reported, ""), None])),
        ("Jin's stop with no stop file",2, vec!["pass"], None, ("error", Unclear), Some("sent"),
            ("bounded", vec![kept("pass", Reported, ""), None])),
        ("Jin told it to stop after one whole report", 2, vec!["pass"], None, ("error", Unclear), Some("signal"),
            ("bounded", vec![kept("pass", Reported, ""), None])),
        ("the bound after two whole reports", 2, vec!["pass", "fail"], None, ("error", Unclear), Some("bound"),
            ("bounded", vec![kept("pass", Reported, ""), kept("fail", Reported, "")])),
    ] {
        let run = TestRun {
            leftovers: vec![], input_gap: 0, outcome: ran.0.into(), reason: Some(ran.1), why: "killed by SIGKILL".into(),
            output: String::new(), duration_ms: 10, rows: vec![], group: None, untracked: Vec::new(),
        };
        let entries = ["one", "two"].into_iter().zip(&reports).map(|(node, said)| {
            (node.into(), ((*said).into(), String::new(), 1, BTreeSet::new()))
        }).collect();
        let shape = |run: TestRun| (run.outcome, run.reason, run.why);
        let actual: (&str, Vec<Kept>) = match split(&cases.each_ref()[..count], entries, code, run, stop) {
            Ok(runs) => ("ok", runs.into_iter().map(|run| Some(shape(run))).collect()),
            Err(RunError::Partial(kept)) => ("partial", kept.into_iter().map(|run| run.map(shape)).collect()),
            Err(RunError::Bounded { kept, .. }) => ("bounded", kept.into_iter().map(|run| run.map(shape)).collect()),
            Err(error) => panic!("{label}: {error:?}"),
        };
        assert_eq!(actual, expected, "{label}");
    }
}
