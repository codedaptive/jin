use super::{split_part, unfinished, RunError, TestCase, TestRun};
use cjin_runner::Ending;
use cjin_cases::TestKind;
use cjin_execution::Stop;
use cjin_rows::Reason;

#[test]
fn split_part_keeps_reported_results_after_a_failed_wait() {
    let cases = ["a", "b", "c"].map(|name| TestCase {
        id: format!("rs:p/unit/lib::{name}"), runner: "rs".into(),
        kind: TestKind::Cargo { root: "p".into(), kind: "unit".into(), target: "lib".into(), name: name.into() },
    });
    let fault = cjin_runner::MetFault::new("cargo", "cargo test", "wait failed", "internal", std::time::Instant::now());
    let mut failed = Vec::new();
    for (label, count, faulted, output, expected) in [
        ("partial", 2, true, "running 2 tests\ntest a ... ok\n", vec![Some("pass"), None]),
        ("single unreported", 1, true, "", vec![None]),
        ("single reported", 1, true, "running 1 test\ntest a ... ok\n", vec![Some("pass")]),
        ("single clean", 1, false, "running 1 test\ntest a ... ok\n", vec![Some("pass")]),
        ("full faulted", 2, true, "running 2 tests\ntest a ... ok\ntest b ... ok\n\ntest result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n", vec![Some("pass"), Some("pass")]),
        ("clean", 2, false, "running 2 tests\ntest a ... ok\ntest b ... ok\n\ntest result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n", vec![Some("pass"), Some("pass")]),
        ("three tests", 3, false, "running 3 tests\ntest a ... ok\ntest b ... ok\ntest c ... ok\n\ntest result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.00s\n", vec![Some("pass"), Some("pass"), Some("pass")]),
    ] {
        let row = std::panic::catch_unwind(|| {
            let clock = std::time::Instant::now();
            let run = TestRun {
                started: std::time::SystemTime::UNIX_EPOCH, started_monotonic: clock,
                ended_at: std::time::SystemTime::UNIX_EPOCH, ended_monotonic: clock,
                evidence: Default::default(), build_records: Default::default(),
                reason: Some(Reason::Unclear), output: output.into(),
                outcome: "pass".into(), duration_ms: Some(12000), file_duration_ms: None, why: "wait failed".into(), leftovers: vec![], input_gap: 0,
                rows: vec![], group: None, untracked: vec![], fault: faulted.then_some(fault.clone()),
            };
            let result = split_part(&run, Some(0), None, &cases.each_ref()[..count], &["a", "b", "c"][..count]);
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
            let timing = if count == 1 { (Some(12000), None) } else { (None, Some(12000)) };
            for result in kept.iter().flatten() {
                assert_eq!((result.duration_ms, result.file_duration_ms), timing, "{label}");
            }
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
        (Reason::Limit, None, "test a ... FAILED\ntest b ... ok", None, [Some(Reason::Reported), Some(Reason::Reported)]),
        (Reason::Limit, None, "test a ... FAILED\ntest b ... ", None, [Some(Reason::Reported), None]),
        (Reason::Limit, None, "running 2 tests\ntest b ... ", None, [None, None]),
        (Reason::Limit, None, "running 2 tests\ntest a ... ok\ntest b ... ", None, [Some(Reason::Reported), None]),
        (Reason::Limit, None, "test a ... FAILED\ntest b ... \nok", None, [Some(Reason::Reported), None]),
        (Reason::Limit, None, "test a ... FAILED\nok", None, [None, None]),
        (Reason::Limit, None, "test a ... FAILED\nhelper says\nok\ntest b ... ok", None, [None, Some(Reason::Reported)]),
        (Reason::Limit, None, "test a ... FAILED\nok\ntest b ... FAILED", None, [None, Some(Reason::Reported)]),
        (Reason::Unclear, None, "test a ... ok", Some(Stop::Cut(cjin_runner::StopKind::Ended)), [Some(Reason::Reported), None]),
        (Reason::Signal("SIGSEGV".into()), None, "test a ... ok", Some(Stop::Cut(cjin_runner::StopKind::Bound)), [Some(Reason::Reported), None]),
    ] {
        let clock = std::time::Instant::now();
        let run = TestRun {
            started: std::time::SystemTime::UNIX_EPOCH, started_monotonic: clock,
            ended_at: std::time::SystemTime::UNIX_EPOCH, ended_monotonic: clock,
            evidence: Default::default(), build_records: Default::default(),
            reason: Some(reason), output: output.into(), outcome: "error".into(), duration_ms: Some(30000), file_duration_ms: None,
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
        assert_eq!(kept.iter().map(|item| item.as_ref().map(|test| test.reason.clone().unwrap())).collect::<Vec<_>>(), expected, "{output}");
        let pass = match output {
            "test a ... FAILED\ntest b ... ok" | "test a ... FAILED\nhelper says\nok\ntest b ... ok" => Some(1),
            "running 2 tests\ntest a ... ok\ntest b ... " => Some(0),
            _ => None,
        };
        if let Some(index) = pass {
            let result = kept[index].as_ref().unwrap();
            assert_eq!((result.outcome.as_str(), result.duration_ms, result.file_duration_ms), ("pass", None, Some(30000)), "{output}");
        }
    }

    let cases = ["a", "b", "c"].map(|name| TestCase {
        id: format!("rs:p/unit/lib::{name}"), runner: "rs".into(),
        kind: TestKind::Cargo { root: "p".into(), kind: "unit".into(), target: "lib".into(), name: name.into() },
    });
    let clock = std::time::Instant::now();
    let run = TestRun {
        started: std::time::SystemTime::UNIX_EPOCH, started_monotonic: clock,
        ended_at: std::time::SystemTime::UNIX_EPOCH, ended_monotonic: clock,
        evidence: Default::default(), build_records: Default::default(),
        reason: Some(Reason::Limit), output: "test a ... FAILED\ntest b ... FAILED\ntest c ... ".into(),
        outcome: "error".into(), duration_ms: Some(12000), file_duration_ms: None, why: String::new(), leftovers: vec![], input_gap: 0,
        rows: vec![], group: None, untracked: Vec::new(), fault: None,
    };
    let kept = unfinished(&run, None, None, &cases.each_ref(), &["a", "b", "c"]).kept;
    assert_eq!(kept.iter().map(Option::is_some).collect::<Vec<_>>(), [true, true, false]);
    for result in kept.iter().flatten() {
        assert_eq!((result.duration_ms, result.file_duration_ms), (None, Some(12000)));
    }
}
