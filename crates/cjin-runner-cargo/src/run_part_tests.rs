use super::{split_part, unfinished, RunError, TestCase, TestRun};
use cjin_runner::Ending;
use cjin_cases::TestKind;
use cjin_execution::Stop;
use cjin_rows::Reason;

#[test]
fn split_part_keeps_reported_results_after_a_failed_wait() {
    let cases = ["a", "b"].map(|name| TestCase {
        id: format!("rs:p/unit/lib::{name}"), runner: "rs".into(),
        kind: TestKind::Cargo { root: "p".into(), kind: "unit".into(), target: "lib".into(), name: name.into() },
    });
    let fault = cjin_runner::MetFault::new("cargo", "cargo test", "wait failed", "internal", std::time::Instant::now());
    let mut failed = Vec::new();
    for (label, count, faulted, output, expected) in [
        ("partial", 2, true, "running 2 tests\ntest a ... ok\n", vec![Some("pass"), None]),
        ("single unreported", 1, true, "", vec![None]),
        ("full faulted", 2, true, "running 2 tests\ntest a ... ok\ntest b ... ok\n\ntest result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n", vec![Some("pass"), Some("pass")]),
        ("clean", 2, false, "running 2 tests\ntest a ... ok\ntest b ... ok\n\ntest result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n", vec![Some("pass"), Some("pass")]),
    ] {
        let row = std::panic::catch_unwind(|| {
            let run = TestRun {
                reason: Some(Reason::Unclear), output: output.into(),
                outcome: "pass".into(), duration_ms: 30, why: "wait failed".into(), leftovers: vec![], input_gap: 0,
                rows: vec![], group: None, untracked: vec![], fault: faulted.then_some(fault.clone()),
            };
            let result = split_part(&run, Some(0), None, &cases.each_ref()[..count], &["a", "b"][..count]);
            let kept = if faulted {
                match result {
                    Err(RunError { ending: Ending::Unfinished { .. }, kept, faults, .. }) => { assert_eq!(faults.as_slice(), std::slice::from_ref(&fault)); kept },
                    other => panic!("{label}: {other:?}"),
                }
            } else {
                result.unwrap().into_iter().map(Some).collect()
            };
            assert_eq!(kept.iter().map(|r| r.as_ref().map(|r| r.outcome.as_str())).collect::<Vec<_>>(), expected);
            assert!(kept.iter().flatten().all(|r| r.fault.is_none()));
        });
        if row.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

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
        (Reason::Limit, None, "running 2 tests\ntest b ... ", None, [None, None]),
        (Reason::Limit, None, "running 2 tests\ntest a ... ok\ntest b ... ", None, [None, None]),
        (Reason::Limit, None, "test a ... FAILED\ntest b ... \nok", None, [Some(Reason::Reported), None]),
        (Reason::Limit, None, "test a ... FAILED\nok", None, [None, None]),
        (Reason::Limit, None, "test a ... FAILED\nhelper says\nok\ntest b ... ok", None, [None, None]),
        (Reason::Limit, None, "test a ... FAILED\nok\ntest b ... FAILED", None, [None, Some(Reason::Reported)]),
        (Reason::Unclear, None, "test a ... ok", Some(Stop::Cut(cjin_runner::StopKind::Ended)), [Some(Reason::Reported), None]),
        (Reason::Signal("SIGSEGV".into()), None, "test a ... ok", Some(Stop::Cut(cjin_runner::StopKind::Bound)), [Some(Reason::Reported), None]),
    ] {
        let run = TestRun {
            reason: Some(reason), output: output.into(), outcome: "error".into(), duration_ms: 30000,
            why: String::new(), leftovers: vec![], input_gap: 0, rows: vec![], group: None,
            untracked: Vec::new(), fault: None,
        };
        let kept = match (stop, unfinished(&run, code, stop, &[&cases[0], &cases[1]], &["a", "b"])) {
            (Some(Stop::Cut(kind)), RunError { ending: Ending::Bounded { stop, .. }, kept, .. }) if kind == stop => kept,
            (None, RunError { ending: Ending::Partial, kept, .. }) => kept,
            (None, RunError { ending: Ending::Unknown { reason: Reason::Unclear, .. }, kept, .. }) => {
                assert!(kept.is_empty(), "{output}");
                assert_eq!(expected, [None, None], "{output}");
                continue;
            }
            other => panic!("{output}: unexpected result {other:?}"),
        };
        assert_eq!(kept.into_iter().map(|item| item.map(|test| test.reason.unwrap())).collect::<Vec<_>>(), expected, "{output}");
    }
}
