// codechi:test zut
use crate::prepare_error::prepare_error;
use cjin_report::Report;
use cjin_runner::{MetFault, RunError};
use std::time::Instant;

fn check_prepare_error(case: u8) {
    let fault = MetFault::new("cargo", "build", "wait failed", "wait-error", Instant::now());
    let (error, message, expected) = match case {
        0 => (RunError::Bounded { message: "bounded with fault".into(), kept: vec![], fault: Some(fault.clone()) },
            "bounded with fault".to_string(), vec![fault.fault]),
        1 => (RunError::Bounded { message: "bounded without fault".into(), kept: vec![], fault: None },
            "bounded without fault".to_string(), vec![]),
        2 => (RunError::Fatal("x".into()), "x".to_string(), vec![]),
        3 => (RunError::Learned(vec!["x".into()]), cjin_cases::ToolFault::internal().line(), vec![]),
        4 => (RunError::Partial(vec![]), cjin_cases::ToolFault::internal().line(), vec![]),
        _ => unreachable!(),
    };
    let mut report = Report::default();
    assert_eq!(prepare_error(error, &mut report), message);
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
}
