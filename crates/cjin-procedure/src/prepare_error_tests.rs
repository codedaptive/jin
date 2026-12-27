// codechi:test zut
use crate::prepare_error::prepare_error;
use cjin_report::Report;
use cjin_runner::{MetFault, RunError, RunFault, StopKind};
use std::time::Instant;

fn check_prepare_error(case: u8) {
    let fault = MetFault::new("cargo", "build", "wait failed", "wait-error", Instant::now());
    let spawn = MetFault::new("cargo", "test", "spawn failed", "spawn-error", Instant::now());
    let failed = |text: &str| RunFault::Failed(text.to_owned());
    let stopped = |kind: StopKind, text: &str| RunFault::Stopped(kind, text.to_owned());
    let (error, returned, expected) = match case {
        0 => (RunError::Bounded { message: "bounded with fault".into(), stop: StopKind::Bound, kept: vec![], fault: Some(fault.clone()) },
            stopped(StopKind::Bound, "bounded with fault"), vec![fault.fault]),
        1 => (RunError::Bounded { message: "bounded without fault".into(), stop: StopKind::Bound, kept: vec![], fault: None },
            stopped(StopKind::Bound, "bounded without fault"), vec![]),
        2 => (RunError::Fatal("x".into()), failed("x"), vec![]),
        3 => (RunError::Learned(vec!["x".into()]), failed(&cjin_cases::ToolFault::internal().line()), vec![]),
        4 => (RunError::Partial(vec![]), failed(&cjin_cases::ToolFault::internal().line()), vec![]),
        5 => (RunError::Bounded { message: "told".into(), stop: StopKind::Ended, kept: vec![], fault: None },
            stopped(StopKind::Ended, "told"), vec![]),
        6 => (RunError::NeverStarted { message: "not started".into(), stop: StopKind::Refused, fault: None },
            stopped(StopKind::Refused, "not started"), vec![]),
        7 => (RunError::NeverStarted { message: "bound before start".into(), stop: StopKind::Bound, fault: Some(spawn.clone()) },
            stopped(StopKind::Bound, "bound before start"), vec![spawn.fault]),
        _ => unreachable!(),
    };
    let mut report = Report::default();
    assert_eq!(prepare_error(error, &mut report), returned);
    assert_eq!(report.faults, expected);
    assert!(report.late_faults.is_empty());
}

macro_rules! cases {
    ($($name:ident: $case:expr),+ $(,)?) => {
        $(#[test] fn $name() { check_prepare_error($case); })+
    };
}

cases! {
    bounded_with_fault: 0,
    bounded_without_fault: 1,
    fatal: 2,
    learned: 3,
    partial: 4,
    told_while_running: 5,
    told_before_starting: 6,
    bound_before_start_with_fault: 7,
}
