// codechi:test zut
use super::Cargo;
use cjin_execution::{Refused, Stop};
use cjin_runner::{Ending, MetFault, RunError, StepFault, StopKind, TestRun};
use std::time::{Duration, Instant};

fn launched(elapsed: Duration) -> TestRun {
    let clock = Instant::now();
    TestRun {
        started: std::time::SystemTime::UNIX_EPOCH, started_monotonic: clock,
        ended_at: std::time::SystemTime::UNIX_EPOCH + elapsed, ended_monotonic: clock + elapsed,
        evidence: Default::default(), build_records: Default::default(),
        leftovers: vec![], input_gap: 0, outcome: String::new(), reason: None, fault: None, why: String::new(),
        output: String::new(), duration_ms: None, file_duration_ms: None, rows: vec![], group: None, untracked: vec![],
    }
}

#[test]
fn mark_fault_preserves_reads_and_the_failure_after_an_exit() {
    let output = "test a ... ok\ntest b ... FAILED\ntest result: FAILED. 1 passed; 1 failed\n";
    let failures = Cargo::refused_failures(Some(101), None, output, &["a", "b"]);
    let mark = MetFault::new("jin", "mark", "write failed", cjin_cases::NO_TEMP_FOLDER, Instant::now());
    let inputs = vec![cjin_rows::Row::new(cjin_rows::WT, "fixture", "digest")];
    let error = RunError::from(Ending::Pending {
        message: mark.cause.clone(), fault: None, tracer_fault: false, unkept: None, retry_on_change: None, reads: vec![],
    }).with_fault(Some(mark.clone()));
    let ran = TestRun {
        evidence: cjin_rows::RunEvidence { created: std::collections::BTreeSet::from(["made".into()]), ..Default::default() },
        ..launched(Duration::from_secs(2))
    };
    let refused = Refused { error, inputs: inputs.clone(), launched: Some(ran.clone()) };
    let result = Cargo::keep_refused(refused, Ok(()), failures);
    assert!(matches!(result.ending, Ending::Pending { reads, .. } if reads == inputs));
    assert_eq!(result.faults, [mark]);
    let [None, Some(failed)] = result.kept.as_slice() else { panic!("{:?}", result.kept) };
    assert_eq!((failed.started, failed.started_monotonic, failed.ended_at), (ran.started, ran.started_monotonic, ran.ended_at));
    assert_eq!(failed.ended_monotonic, ran.started_monotonic + Duration::from_secs(2));
    assert_eq!(failed.evidence, ran.evidence);
    assert_eq!(failed.rows, inputs);
    assert_eq!(failed.outcome, "fail");
    assert_eq!(failed.reason, Some(cjin_rows::Reason::Reported));
    assert_eq!(failed.output, "test b ... FAILED");
}

#[test]
fn registration_fault_keeps_priority_and_cut_failure_without_the_pass() {
    let met = Instant::now();
    let first = MetFault::new("cargo", "register", "failed", "internal", met);
    let mark = MetFault::new("jin", "mark", "write failed", cjin_cases::NO_TEMP_FOLDER, met);
    let error = RunError::from(Ending::Pending {
        message: mark.cause.clone(), fault: None, tracer_fault: false, unkept: None, retry_on_change: None, reads: vec![],
    }).with_fault(Some(mark.clone()));
    let failures = Cargo::refused_failures(None, Some(Stop::Cut(StopKind::Bound)), "test a ... ok\ntest b ... FAILED\n", &["a", "b"]);
    let refused = Refused { error, inputs: vec![], launched: Some(launched(Duration::ZERO)) };
    let result = Cargo::keep_refused(refused, Err(StepFault::Tool(first.clone())), failures);
    assert_eq!(result.ending, Ending::Fatal(first.cause.clone()));
    assert_eq!(result.faults, [first, mark]);
    let [None, Some(failed)] = result.kept.as_slice() else { panic!("{:?}", result.kept) };
    assert_eq!(failed.outcome, "fail");
    assert_eq!(failed.output, "test b ... FAILED");
}

#[test]
fn registration_stop_outranks_unkept_but_a_plain_bound_does_not() {
    use cjin_runner::{RunFault, Unkept};
    let mark = MetFault::new("jin", "mark", "write failed", cjin_cases::NO_TEMP_FOLDER, Instant::now());
    for (stop, unkept, fault, met, promote) in [
        (StopKind::Ended, Some(Unkept::LateReports), None, None, true),
        (StopKind::Ended, Some(Unkept::Changed("fixture".into())), None, None, true),
        (StopKind::Ended, None, None, Some(&mark), true),
        (StopKind::Ended, None, Some("write failed".into()), None, true),
        (StopKind::Bound, Some(Unkept::LateReports), None, None, false),
        (StopKind::Bound, Some(Unkept::Changed("fixture".into())), None, None, false),
        (StopKind::Bound, None, None, Some(&mark), false),
        (StopKind::Bound, None, Some("write failed".into()), None, false),
        (StopKind::Bound, None, None, None, true),
    ] {
        let pending = Ending::Pending {
            message: "refused".into(), fault, tracer_fault: false, unkept, retry_on_change: None, reads: vec![],
        };
        let refused = Refused { error: RunError::from(pending.clone()).with_fault(met.cloned()), inputs: vec![], launched: None };
        let step = StepFault::Run(RunFault::Stopped(stop, "register".into()));
        let result = Cargo::keep_refused(refused, Err(step), vec![]);
        let expected = if promote { Ending::Bounded { message: "register".into(), stop } } else { pending };
        assert_eq!(result.ending, expected, "{stop:?}");
        assert_eq!(result.faults.as_slice(), met.cloned().as_slice(), "{stop:?}");
    }
}

macro_rules! keep_finished_rows {
    ($($name:ident => $label:literal),* $(,)?) => {$ (
        #[test]
        fn $name() { keep_finished_row($label); }
    )*};
}

keep_finished_rows! {
    keep_finished_keeps_only_finished_results_of_a_faulted_run => "one",
    keep_finished_one_finished => "one finished",
    keep_finished_one_unfaulted => "one unfaulted",
    keep_finished_finished_failure => "finished failure",
    keep_finished_nothing_finished => "nothing finished",
    keep_finished_existing_wins => "existing wins",
    keep_finished_other_error => "other error",
    keep_finished_tool_fault_keeps_finished => "tool fault keeps finished",
}

fn keep_finished_row(selected: &str) {
    let met = Instant::now();
    let f1 = MetFault::new("cargo", "cargo test", "first", "internal", met);
    let f2 = MetFault::new("cargo", "cargo test", "wait failed", "internal", met);
    for (label, count, names, run_fault, output, existing, bounded, expected_fault, kept_kind) in [
        ("one", 1, &["a"][..], Some(f2.clone()), "", None, true, Some(f2.clone()), "one empty"),
        ("one finished", 1, &["a"][..], Some(f2.clone()), "test a ... FAILED\n", None, true, None, "one failure"),
        ("one unfaulted", 1, &["a"][..], None, "", None, true, None, "whole"),
        ("finished failure", 2, &["a", "b"][..], Some(f2.clone()), "test a ... FAILED\n", None, true, None, "failure"),
        ("nothing finished", 2, &["a", "b"][..], Some(f2.clone()), "", None, true, Some(f2.clone()), "empty"),
        ("existing wins", 2, &["a", "b"][..], Some(f2.clone()), "", Some(f1.clone()), true, Some(f1.clone()), "empty"),
        ("other error", 1, &["a", "b"][..], Some(f2.clone()), "", None, false, None, "other"),
        ("tool fault keeps finished", 2, &["a", "b"][..], Some(f2.clone()), "test a ... FAILED\n", None, false, None, "tool"),
    ] {
        if label != selected { continue; }
        let clock = Instant::now();
        let run = TestRun {
            started: std::time::SystemTime::UNIX_EPOCH, started_monotonic: clock,
            ended_at: std::time::SystemTime::UNIX_EPOCH, ended_monotonic: clock,
            evidence: Default::default(), build_records: Default::default(),
            leftovers: vec![], input_gap: 0, outcome: "error".into(), reason: None,
            fault: run_fault, why: "wait failed".into(), output: output.into(), duration_ms: Some(30), file_duration_ms: None,
            rows: vec![], group: None, untracked: vec![],
        };
        let error = if bounded {
            RunError::from(Ending::Bounded { message: "bound".into(), stop: StopKind::Bound }).with_fault(existing)
        } else if kept_kind == "tool" {
            RunError::from(cjin_runner::StepFault::Tool(f1.clone()))
        } else { RunError::from(Ending::Fatal("other".into())) };
        let result = Cargo::keep_finished(error, run.clone(), count, names);
        if kept_kind == "other" {
            assert_eq!(result, RunError::from(Ending::Fatal("other".into()))
                .with_kept(vec![None, None]).with_fault(Some(f2.clone())));
            return;
        }
        if kept_kind == "tool" {
            assert_eq!(result, RunError::from(Ending::Fatal("cargo: cargo test: first".into()))
                .with_fault(Some(f1.clone())).with_kept(vec![Some(TestRun {
                    reason: Some(cjin_rows::Reason::Reported), fault: Some(f2.clone()), duration_ms: None, file_duration_ms: Some(30),
                    outcome: "fail".into(), output: "test a ... FAILED".into(), why: String::new(), ..run
                }), None]));
            return;
        }
        let RunError { ending: Ending::Bounded { message, stop }, kept, faults, .. } = result else { panic!("{label}: {result:?}") };
        assert_eq!(message, "bound");
        assert_eq!(stop, StopKind::Bound);
        assert_eq!(faults.into_iter().next(), expected_fault);
        let expected = match kept_kind {
            "whole" => vec![Some(run)],
            "one failure" => vec![Some(TestRun {
                reason: Some(cjin_rows::Reason::Reported), fault: Some(f2.clone()), duration_ms: Some(30), file_duration_ms: None,
                outcome: "fail".into(), output: "test a ... FAILED".into(), why: String::new(), ..run
            })],
            "failure" => vec![Some(TestRun {
                reason: Some(cjin_rows::Reason::Reported), fault: Some(f2.clone()), duration_ms: None, file_duration_ms: Some(30),
                outcome: "fail".into(), output: "test a ... FAILED".into(), why: String::new(), ..run
            }), None],
            "one empty" => vec![None],
            "empty" => vec![None, None],
            _ => panic!("unexpected row"),
        };
        assert_eq!(kept, expected);
    }
}
