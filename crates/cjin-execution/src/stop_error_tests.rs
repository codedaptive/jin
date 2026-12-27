// codechi:test zut
use super::stop_error::stop_error;
use cjin_runner::{MetFault, RunError, StopKind};
use std::time::Instant;

#[test]
fn a_stop_is_bounded_only_when_the_run_started() {
    let late = MetFault::new("python3", "pytest", "not installed", "tool-missing", Instant::now());
    for (label, stop, refused, fault, expected) in [
        ("plain cut", StopKind::Ended, false, None,
            RunError::Bounded { message: "p:test stopped".into(), stop: StopKind::Ended, kept: vec![None, None], fault: None }),
        ("refused", StopKind::Refused, true, None,
            RunError::NeverStarted { message: "p:test stopped".into(), stop: StopKind::Refused, fault: None }),
        ("late fault", StopKind::Bound, false, Some(late.clone()),
            RunError::NeverStarted { message: "p:test stopped".into(), stop: StopKind::Bound, fault: Some(late) }),
    ] {
        assert_eq!(stop_error("p:test stopped".into(), stop, 2, refused, fault), expected, "{label}");
    }
}
