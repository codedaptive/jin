// codechi:test zut
use super::before_start;
use crate::{Ending, MetFault, RunError, RunFault, StopKind};
use std::time::Instant;

#[test]
fn before_start_converts_only_bounded_errors() {
    enum Input {
        Fault(RunFault),
        Error(RunError),
    }
    let fault = MetFault::new("cargo", "cargo test", "not installed", "tool-missing", Instant::now());
    let pending = RunError::from(Ending::Pending {
        message: "waiting".into(), fault: None, tracer_fault: false, tree_changed: false,
        retry_on_change: None, reads: vec![],
    });
    let mut failed = Vec::new();
    for (label, input, expected) in [
        ("bound", Input::Fault(RunFault::Stopped(StopKind::Bound, "m".into())),
            RunError::from(Ending::NeverStarted { message: "m".into(), stop: StopKind::Bound })),
        ("refused", Input::Fault(RunFault::Stopped(StopKind::Refused, "m".into())),
            RunError::from(Ending::NeverStarted { message: "m".into(), stop: StopKind::Refused })),
        ("failed", Input::Fault(RunFault::Failed("x".into())), RunError::from(Ending::Fatal("x".into()))),
        ("late fault", Input::Error(RunError::from(Ending::Bounded {
            message: "m".into(), stop: StopKind::Bound,
        }).with_fault(Some(fault.clone()))),
            RunError::from(Ending::NeverStarted { message: "m".into(), stop: StopKind::Bound }).with_fault(Some(fault))),
        ("pending", Input::Error(pending.clone()), pending),
    ] {
        let row = std::panic::catch_unwind(|| {
            let actual = match input {
                Input::Fault(error) => before_start(error),
                Input::Error(error) => before_start(error),
            };
            assert_eq!(actual, expected, "{label}");
        });
        if row.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
