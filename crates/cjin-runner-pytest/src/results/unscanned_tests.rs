// codechi:test zut
use super::unscanned;
use crate::results::Reports;
use cjin_cases::{TestCase, TestKind};
use cjin_runner::{Ending, MetFault, RunError, TestRun};
use std::time::Instant;

macro_rules! no_early_rows {
    ($($name:ident => $faulted:literal),* $(,)?) => {$ (
        #[test]
        fn $name() { unscanned_without_early_reports($faulted); }
    )*};
}

no_early_rows! {
    faulted_without_early_reports => true,
    unfaulted_without_early_reports => false,
}

fn unscanned_without_early_reports(faulted: bool) {
    let fault = MetFault::new("pytest", "pytest", "wait failed", "internal", Instant::now());
    let cases = [
        TestCase { id: "pytest:a".into(), runner: "pytest".into(), kind: TestKind::Pytest { node: "a".into() } },
        TestCase { id: "pytest:b".into(), runner: "pytest".into(), kind: TestKind::Pytest { node: "b".into() } },
    ];
    let run = TestRun {
        leftovers: vec![], input_gap: 0, outcome: "error".into(), reason: None,
        fault: faulted.then(|| fault.clone()), why: "wait failed".into(), output: String::new(), duration_ms: 30,
        rows: vec![], group: None, untracked: vec![],
    };
    let expected = faulted.then(|| RunError::from(Ending::Unfinished {
        message: "pytest: pytest: wait failed: no result; the next call runs it".into(),
    }).with_kept(vec![None, None]).with_fault(Some(fault)));
    assert_eq!(unscanned(&[&cases[0], &cases[1]], &Reports::default(), &run, "scan failed"), expected);
}

#[test]
fn unscanned_keeps_early_reports_after_a_failed_wait() {
    let fault = MetFault::new("pytest", "pytest", "wait failed", "internal", Instant::now());
    let cases = [
        TestCase { id: "pytest:a".into(), runner: "pytest".into(), kind: TestKind::Pytest { node: "a".into() } },
        TestCase { id: "pytest:b".into(), runner: "pytest".into(), kind: TestKind::Pytest { node: "b".into() } },
    ];
    let early = Reports::from([("b".into(), ("fail".into(), "failure".into(), 7, Default::default()))]);
    let mut failed = Vec::new();
    for (label, input_fault) in [
        ("faulted", Some(fault.clone())),
        ("unfaulted", None),
    ] {
        let row = std::panic::catch_unwind(|| {
            let run = TestRun {
                leftovers: vec![], input_gap: 0, outcome: "error".into(), reason: None,
                fault: input_fault.clone(), why: "wait failed".into(), output: String::new(), duration_ms: 30,
                rows: vec![], group: None, untracked: vec![],
            };
            let expected = TestRun {
                leftovers: vec![], input_gap: 0, outcome: "fail".into(), reason: Some(cjin_rows::Reason::Reported),
                fault: None, why: String::new(),
                output: "failure\n\nJin: scan failed, so this result keeps only the inputs the tracer saw, without pytest's own records of them.".into(),
                duration_ms: 7, rows: vec![], group: None, untracked: vec![],
            };
            let kept = vec![None, Some(expected)];
            let expected = match input_fault.clone() {
                Some(fault) => RunError::from(Ending::Unfinished {
                    message: "pytest: pytest: wait failed: no result; the next call runs it".into(),
                }).with_kept(kept).with_fault(Some(fault)),
                None => RunError::from(Ending::Partial).with_kept(kept),
            };
            assert_eq!(unscanned(&[&cases[0], &cases[1]], &early, &run, "scan failed"), Some(expected));
        });
        if row.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
