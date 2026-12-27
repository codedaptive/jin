// codechi:test zut
use super::stop_error::stop_error;
use cjin_runner::{MetFault, RunError, StopKind};
use std::time::{Duration, Instant};

#[test]
fn a_stop_is_bounded_only_when_the_run_started() {
    let late = MetFault::new("python3", "pytest", "not installed", "tool-missing", Instant::now());
    let limit = Duration::from_secs(3);
    let mut failed = Vec::new();
    for (label, stop, refused, fault, expected) in [
        ("plain cut", StopKind::Ended, false, None,
            RunError::Bounded { message: super::stop_message("p:test", limit, StopKind::Ended), stop: StopKind::Ended, kept: vec![None, None], fault: None }),
        ("bound cut", StopKind::Bound, false, None,
            RunError::Bounded { message: super::stop_message("p:test", limit, StopKind::Bound), stop: StopKind::Bound, kept: vec![None, None], fault: None }),
        ("refused", StopKind::Refused, true, None,
            RunError::NeverStarted { message: cjin_runner::stop_text(StopKind::Refused, "p:test"), stop: StopKind::Refused, fault: None }),
        ("late fault", StopKind::Bound, false, Some(late.clone()),
            RunError::NeverStarted { message: cjin_runner::stop_text(StopKind::Bound, "p:test"), stop: StopKind::Bound, fault: Some(late) }),
    ] {
        let row = std::panic::catch_unwind(|| {
            let actual = stop_error("p:test", limit, stop, 2, refused, fault);
            if let RunError::NeverStarted { message, stop: StopKind::Bound, .. } = &actual {
                assert!(!message.contains("after"), "{label}: {message}");
            }
            assert_eq!(actual, expected, "{label}");
        });
        if row.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
