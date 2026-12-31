// codechi:test zut
use super::stop_error::stop_error;
use cjin_runner::{Ending, MetFault, RunError, StopKind};
use std::time::{Duration, Instant};

#[test]
fn a_stop_is_bounded_only_when_the_run_started() {
    let late = MetFault::new("python3", "pytest", "not installed", "tool-missing", Instant::now());
    let limit = Duration::from_secs(3);
    let mut failed = Vec::new();
    for (label, stop, refused, fault, expected) in [
        ("plain cut", StopKind::Ended, false, None,
            RunError::from(Ending::Bounded { message: super::stop_message("p:test", limit, StopKind::Ended), stop: StopKind::Ended }).with_kept(vec![None, None])),
        ("bound cut", StopKind::Bound, false, None,
            RunError::from(Ending::Bounded { message: super::stop_message("p:test", limit, StopKind::Bound), stop: StopKind::Bound }).with_kept(vec![None, None])),
        ("refused", StopKind::Refused, true, None,
            RunError::from(Ending::NeverStarted { message: cjin_runner::stop_text(StopKind::Refused, "p:test"), stop: StopKind::Refused })),
        ("late fault", StopKind::Bound, false, Some(late.clone()),
            RunError::from(Ending::NeverStarted { message: cjin_runner::stop_text(StopKind::Bound, "p:test"), stop: StopKind::Bound }).with_fault(Some(late))),
    ] {
        let row = std::panic::catch_unwind(|| {
            let actual = stop_error("p:test", limit, stop, 2, refused, fault);
            if let Ending::NeverStarted { message, stop: StopKind::Bound } = &actual.ending {
                assert!(!message.contains("after"), "{label}: {message}");
            }
            assert_eq!(actual, expected, "{label}");
        });
        if row.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
