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
        build_records: Default::default(),
        started: std::time::SystemTime::UNIX_EPOCH, started_monotonic: Instant::now(),
        ended_at: std::time::SystemTime::UNIX_EPOCH, ended_monotonic: Instant::now(), evidence: Default::default(),
        leftovers: vec![], input_gap: 0, outcome: "error".into(), reason: None,
        fault: faulted.then(|| fault.clone()), why: "wait failed".into(), output: String::new(), duration_ms: Some(30), file_duration_ms: None,
        rows: vec![], group: None, untracked: vec![],
    };
    let expected = faulted.then(|| RunError::from(Ending::Unfinished {
        message: "pytest: pytest: wait failed: no result; the next call runs it".into(),
    }).with_kept(vec![None, None]).with_fault(Some(fault)));
    assert_eq!(unscanned(&[&cases[0], &cases[1]], &Reports::default(), &run, "scan failed"), expected);
}

macro_rules! early_rows {
    ($($name:ident => ($grouped:literal, $faulted:literal)),* $(,)?) => {$ (
        #[test]
        fn $name() { unscanned_keeps_early_reports($grouped, $faulted); }
    )*};
}

early_rows! {
    unscanned_single_faulted => (false, true),
    unscanned_single_unfaulted => (false, false),
    unscanned_grouped_faulted => (true, true),
    unscanned_grouped_unfaulted => (true, false),
}

fn unscanned_keeps_early_reports(grouped: bool, faulted: bool) {
    let fault = MetFault::new("pytest", "pytest", "wait failed", "internal", Instant::now());
    let cases = [
        TestCase { id: "pytest:a".into(), runner: "pytest".into(), kind: TestKind::Pytest { node: "a".into() } },
        TestCase { id: "pytest:b".into(), runner: "pytest".into(), kind: TestKind::Pytest { node: "b".into() } },
    ];
    let early = Reports::from([("b".into(), ("fail".into(), "failure".into(), 7, Default::default()))]);
    let input_fault = faulted.then_some(fault);
    let epoch = std::time::SystemTime::UNIX_EPOCH;
    let (started, ended_at) = (epoch + std::time::Duration::from_secs(1), epoch + std::time::Duration::from_secs(2));
    let started_monotonic = Instant::now();
    let ended_monotonic = started_monotonic + std::time::Duration::from_secs(1);
    let evidence = cjin_rows::RunEvidence { created: std::collections::BTreeSet::from(["made".into()]), ..Default::default() };
    let run = TestRun {
        build_records: Default::default(),
        started, started_monotonic, ended_at, ended_monotonic, evidence: evidence.clone(),
        leftovers: vec![], input_gap: 0, outcome: "error".into(), reason: None,
        fault: input_fault.clone(), why: "wait failed".into(), output: String::new(), duration_ms: Some(30), file_duration_ms: None,
        rows: vec![], group: None, untracked: vec![],
    };
    let expected = TestRun {
        build_records: Default::default(),
        started, started_monotonic, ended_at, ended_monotonic, evidence,
        leftovers: vec![], input_gap: 0, outcome: "fail".into(), reason: Some(cjin_rows::Reason::Reported),
        fault: None, why: String::new(),
        output: "failure\n\nJin: scan failed, so this result keeps only the inputs the tracer saw, without pytest's own records of them.".into(),
        duration_ms: Some(7), file_duration_ms: Some(23), rows: vec![], group: None, untracked: vec![],
    };
    let (selected, kept) = if grouped {
        (vec![&cases[0], &cases[1]], vec![None, Some(expected)])
    } else {
        (vec![&cases[1]], vec![Some(expected)])
    };
    let expected = match input_fault {
        Some(fault) => RunError::from(Ending::Unfinished {
            message: "pytest: pytest: wait failed: no result; the next call runs it".into(),
        }).with_kept(kept).with_fault(Some(fault)),
        None => RunError::from(Ending::Partial).with_kept(kept),
    };
    assert_eq!(unscanned(&selected, &early, &run, "scan failed"), Some(expected));
}
