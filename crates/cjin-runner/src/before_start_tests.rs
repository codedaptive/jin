// codechi:test zut
use super::before_start;
use crate::{Ending, MetFault, RunError, RunFault, StepFault, StopKind};
use cjin_cases::ToolFault;
use std::time::Instant;

#[test]
fn before_start_converts_only_bounded_errors() {
    enum Input {
        Fault(RunFault),
        Error(RunError),
        Step(StepFault),
    }
    let no_temp = MetFault {
        fault: ToolFault::new("no-temp-folder", "The same command once the temporary folder is one Jin can write"),
        cause: "Jin cannot make a scratch home in the temporary folder /tmp/x: Not a directory (os error 20)".into(),
        met: Instant::now(),
    };
    let fault = MetFault::new("cargo", "cargo test", "not installed", "tool-missing", Instant::now());
    let pending = RunError::from(Ending::Pending {
        message: "waiting".into(), fault: None, tracer_fault: false, changed: None,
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
        ("no-temp-folder", Input::Step(StepFault::Tool(no_temp.clone())), RunError {
            ending: Ending::Fatal(no_temp.cause.clone()), faults: vec![no_temp], kept: vec![], started: false,
        }),
    ] {
        let row = std::panic::catch_unwind(|| {
            let actual = match input {
                Input::Fault(error) => before_start(error),
                Input::Error(error) => before_start(error),
                Input::Step(error) => before_start(error),
            };
            assert_eq!(actual, expected, "{label}");
        });
        if row.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
