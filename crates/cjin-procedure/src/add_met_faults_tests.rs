// codechi:test zut
use crate::add_met_faults::add_met_faults;
use cjin_report::{LateFault, Report};
use cjin_runner::MetFault;
use std::time::{Duration, Instant};

fn check_add_met_faults(case: u8) {
    let t0 = Instant::now();
    let t1 = t0 + Duration::from_secs(1);
    let t2 = t0 + Duration::from_secs(2);
    let (met, stopped, has_fault, is_late) = match case {
        0 => (t0, Some(t1), true, false),
        1 => (t2, Some(t1), true, true),
        2 => (t1, Some(t1), true, true),
        3 => (t2, None, true, false),
        4 => (t0, Some(t1), false, false),
        _ => unreachable!(),
    };
    let fault = MetFault::new("cargo", "build", "wait failed", "wait-error", met);
    let input = if has_fault { vec![fault.clone()] } else { vec![] };
    let expected_faults = if has_fault { vec![fault.fault.clone()] } else { vec![] };
    let expected_late = if is_late {
        vec![LateFault { fault: fault.fault, met }]
    } else {
        vec![]
    };
    let mut report = Report::default();
    add_met_faults(&mut report, input, stopped);
    assert_eq!(report.faults, expected_faults);
    assert_eq!(report.late_faults, expected_late);
    assert_eq!(report.findings, if has_fault { vec!["cargo: build: wait failed"] } else { vec![] });
}

macro_rules! cases {
    ($($name:ident: $case:expr),+ $(,)?) => {
        $(#[test] fn $name() { check_add_met_faults($case); })+
    };
}

cases! {
    before_stop: 0,
    after_stop: 1,
    at_stop: 2,
    no_stop: 3,
    no_faults: 4,
}
