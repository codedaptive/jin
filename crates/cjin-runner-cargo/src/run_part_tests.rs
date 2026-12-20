use super::{unfinished, Reason, RunError, TestCase, TestRun};
use cjin_cases::TestKind;
use cjin_execution::Stop;

#[test]
fn completed_keeps_reported_rows_or_marks_every_case_unclear() {
    let run = TestRun {
        reason: Some(Reason::Exit(101)), output: "full output".into(), outcome: "fail".into(), duration_ms: 15,
        why: "group".into(), leftovers: vec![], input_gap: 1, rows: vec![], group: None, untracked: vec![],
    };
    for (verdicts, reason, why, expected) in [
        (Ok(vec![("pass".into(), "a".into()), ("fail".into(), "b".into())]),
         Reason::Reported, "", [("pass", "a"), ("fail", "b")]),
        (Err("mismatch".into()), Reason::Unclear, "mismatch", [("error", "full output"); 2]),
    ] {
        let rows = super::completed(run.clone(), 2, verdicts);
        assert_eq!(rows, expected.map(|(outcome, output)| TestRun {
            reason: Some(reason.clone()), outcome: outcome.into(), output: output.into(),
            duration_ms: 7, why: why.into(), ..run.clone()
        }), "{reason:?}");
    }
}

#[test]
fn unfinished_reasons() {
    let cases = ["a", "b"].map(|name| TestCase {
        id: format!("rs:p/unit/lib::{name}"), runner: "rs".into(),
        kind: TestKind::Cargo { root: "p".into(), kind: "unit".into(), target: "lib".into(), name: name.into() },
    });
    for (reason, output, stop, expected) in [
        (Reason::Exit(101), "test a ... FAILED", None, [Some(Reason::Reported), None]),
        (Reason::Unclear, "test b ... ", Some(Stop::Quiet), [None, Some(Reason::Limit)]),
        (Reason::Signal("SIGSEGV".into()), "test a ... ok", Some(Stop::Bound), [Some(Reason::Reported), None]),
    ] {
        let run = TestRun {
            reason: Some(reason), output: output.into(), outcome: "error".into(), duration_ms: 30000,
            why: String::new(), leftovers: vec![], input_gap: 0, rows: vec![], group: None,
            untracked: Vec::new(),
        };
        let kept = match (stop, unfinished(&run, stop, &[&cases[0], &cases[1]], &["a", "b"])) {
            (Some(Stop::Bound), RunError::Bounded { kept, .. }) => kept,
            (None | Some(Stop::Quiet), RunError::Partial(kept)) => kept,
            other => panic!("{output}: unexpected result {other:?}"),
        };
        assert_eq!(kept.into_iter().map(|item| item.map(|test| test.reason.unwrap())).collect::<Vec<_>>(), expected, "{output}");
    }
}
