use super::{unfinished, RunError, TestCase, TestRun};
use cjin_cases::TestKind;
use cjin_execution::Stop;
use cjin_rows::Reason;

#[test]
fn unfinished_reasons() {
    let cases = ["a", "b"].map(|name| TestCase {
        id: format!("rs:p/unit/lib::{name}"), runner: "rs".into(),
        kind: TestKind::Cargo { root: "p".into(), kind: "unit".into(), target: "lib".into(), name: name.into() },
    });
    for (reason, code, output, stop, expected) in [
        (Reason::Exit(101), Some(101), "test a ... FAILED\ntest result: FAILED. 0 passed; 1 failed", None, [Some(Reason::Reported), None]),
        (Reason::Limit, None, "test a ... FAILED\ntest b ... ok", None, [Some(Reason::Reported), None]),
        (Reason::Limit, None, "test a ... FAILED\ntest b ... ", None, [Some(Reason::Reported), None]),
        (Reason::Limit, None, "test a ... FAILED\ntest b ... \nok", None, [Some(Reason::Reported), None]),
        (Reason::Limit, None, "test a ... FAILED\nok", None, [None, None]),
        (Reason::Limit, None, "test a ... FAILED\nhelper says\nok\ntest b ... ok", None, [None, None]),
        (Reason::Limit, None, "test a ... FAILED\nok\ntest b ... FAILED", None, [None, Some(Reason::Reported)]),
        (Reason::Unclear, None, "test b ... ", Some(Stop::Quiet), [None, Some(Reason::Limit)]),
        (Reason::Unclear, None, "test a ... ok", Some(Stop::Cut(cjin_runner::StopKind::Ended)), [Some(Reason::Reported), None]),
        (Reason::Signal("SIGSEGV".into()), None, "test a ... ok", Some(Stop::Cut(cjin_runner::StopKind::Bound)), [Some(Reason::Reported), None]),
    ] {
        let run = TestRun {
            reason: Some(reason), output: output.into(), outcome: "error".into(), duration_ms: 30000,
            why: String::new(), leftovers: vec![], input_gap: 0, rows: vec![], group: None,
            untracked: Vec::new(),
        };
        let kept = match (stop, unfinished(&run, code, stop, &[&cases[0], &cases[1]], &["a", "b"])) {
            (Some(Stop::Cut(kind)), RunError::Bounded { stop, kept, .. }) if kind == stop => kept,
            (None | Some(Stop::Quiet), RunError::Partial(kept)) => kept,
            (None, RunError::Unknown { reason: Reason::Unclear, .. }) => vec![None, None],
            other => panic!("{output}: unexpected result {other:?}"),
        };
        assert_eq!(kept.into_iter().map(|item| item.map(|test| test.reason.unwrap())).collect::<Vec<_>>(), expected, "{output}");
    }
}
