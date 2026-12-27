// codechi:test zut
use super::Cargo;
use cjin_runner::{MetFault, RunError, StopKind, TestRun};
use std::time::Instant;

macro_rules! after_learning_rows {
    ($($name:ident => $row:literal),* $(,)?) => {$ (
        #[test]
        fn $name() { after_learning_row($row); }
    )*};
}

after_learning_rows! {
    after_learning_faulted_keeps_finished => 0,
    after_learning_unfaulted_keeps_failures => 1,
    after_learning_bounded_keeps_fault_on_first_reported => 2,
    after_learning_fatal_is_unchanged => 3,
    after_learning_unfaulted_bounded_keeps_failures => 4,
    after_learning_never_started_carries_wait_fault => 5,
    after_learning_never_started_existing_fault_wins => 6,
    after_learning_never_started_unfaulted_keeps_failures => 7,
}

fn after_learning_row(row: u8) {
    let fault = MetFault::new("cargo", "cargo test", "wait failed", "internal", Instant::now());
    let other = MetFault::new("cargo", "cargo test", "other", "internal", fault.met);
    let run = TestRun {
        leftovers: vec![], input_gap: 0, outcome: "error".into(), reason: None,
        fault: None, why: "wait failed".into(), output: "test a ... ok\ntest b ... FAILED\n".into(),
        duration_ms: 30, rows: vec![], group: None, untracked: vec![],
    };
    let reported = |outcome: &str, output: &str, fault: Option<MetFault>| TestRun {
        leftovers: vec![], input_gap: 0, outcome: outcome.into(), reason: Some(cjin_rows::Reason::Reported),
        fault, why: String::new(), output: output.into(), duration_ms: 10,
        rows: vec![], group: None, untracked: vec![],
    };
    let failures = vec![None, Some(("fail".into(), "test b ... FAILED".into())), None];
    let pass = || reported("pass", "test a ... ok", None);
    let fail = |fault| reported("fail", "test b ... FAILED", fault);
    let bounded = || RunError::Bounded {
        message: "time".into(), stop: StopKind::Bound, kept: vec![], fault: None,
    };
    let (input_fault, preparation, expected) = match row {
        0 => (Some(fault.clone()), Ok(()), RunError::Unfinished {
            message: "cargo: cargo test: wait failed: no result; the next call runs it".into(),
            kept: vec![Some(pass()), Some(fail(None)), None], fault: Some(fault.clone()),
        }),
        1 => (None, Ok(()), RunError::Partial(vec![None, Some(fail(None)), None])),
        2 => (Some(fault.clone()), Err(bounded()), RunError::Bounded {
            message: "time".into(), stop: StopKind::Bound,
            kept: vec![Some(reported("pass", "test a ... ok", Some(fault.clone()))), Some(fail(None)), None], fault: None,
        }),
        3 => (Some(fault.clone()), Err(RunError::Fatal("lost".into())), RunError::Fatal("lost".into())),
        4 => (None, Err(bounded()), RunError::Bounded {
            message: "time".into(), stop: StopKind::Bound,
            kept: vec![None, Some(fail(None)), None], fault: None,
        }),
        5 => (Some(fault.clone()), Err(RunError::NeverStarted {
            message: "never".into(), stop: StopKind::Bound, fault: None,
        }), RunError::Bounded {
            message: "never".into(), stop: StopKind::Bound,
            kept: vec![Some(reported("pass", "test a ... ok", Some(fault.clone()))), Some(fail(None)), None], fault: None,
        }),
        6 => (Some(fault.clone()), Err(RunError::NeverStarted {
            message: "never".into(), stop: StopKind::Bound, fault: Some(other.clone()),
        }), RunError::Bounded {
            message: "never".into(), stop: StopKind::Bound,
            kept: vec![Some(reported("pass", "test a ... ok", Some(fault.clone()))), Some(fail(None)), None], fault: Some(other.clone()),
        }),
        7 => (None, Err(RunError::NeverStarted {
            message: "never".into(), stop: StopKind::Bound, fault: None,
        }), RunError::Bounded {
            message: "never".into(), stop: StopKind::Bound,
            kept: vec![None, Some(fail(None)), None], fault: None,
        }),
        _ => unreachable!(),
    };
    assert_eq!(Cargo::after_learning(&run, input_fault, preparation, &["a", "b", "c"], failures), expected);
}

#[test]
fn reported_copies_do_not_carry_the_run_fault() {
    let run = TestRun {
        leftovers: vec![], input_gap: 0, outcome: "error".into(), reason: None,
        fault: Some(MetFault::new("cargo", "cargo test", "wait failed", "internal", Instant::now())),
        why: "wait failed".into(), output: String::new(), duration_ms: 30,
        rows: vec![], group: None, untracked: vec![],
    };
    let kept = Cargo::reported(&run, vec![Some(("fail".into(), "x".into())), None]);
    assert_eq!(kept.len(), 2);
    let first = kept[0].as_ref().unwrap();
    assert_eq!(first.outcome, "fail");
    assert_eq!(first.output, "x");
    assert!(first.fault.is_none());
    assert!(kept[1].is_none());
}
