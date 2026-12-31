// codechi:test zut
use super::late_start::late_start;
use cjin_tracer::StartFault;
use std::time::{Duration, Instant};

fn check_late_start(offset: i64, has_fault: bool, has_deadline: bool, expected: bool) {
    let deadline = Instant::now();
    let met = if offset < 0 {
        deadline - Duration::from_millis(100)
    } else if offset > 0 {
        deadline + Duration::from_millis(100)
    } else {
        deadline
    };
    let fault = StartFault { reason: "tool-missing".into(), cause: "not installed".into(), met };
    let result = late_start(has_fault.then_some(&fault), has_deadline.then_some(deadline), "python3", "pytest");
    match (result, expected) {
        (Some(actual), true) => {
            assert_eq!(actual.fault.reason, "tool-missing");
            assert_eq!(actual.cause, "python3: pytest: not installed");
            assert_eq!(actual.met, met);
        }
        (None, false) => {}
        (actual, _) => panic!("unexpected late start: {actual:?}"),
    }
}

macro_rules! late_start_cases {
    ($( $name:ident: ($offset:expr, $fault:expr, $deadline:expr, $expected:expr) ),+ $(,)?) => {
        $(#[test] fn $name() { check_late_start($offset, $fault, $deadline, $expected); })+
    };
}

late_start_cases! {
    met_after_bound: (1, true, true, true),
    met_at_bound: (0, true, true, true),
    met_before_bound: (-1, true, true, false),
    no_deadline: (1, true, false, false),
    no_fault: (1, false, true, false),
}
