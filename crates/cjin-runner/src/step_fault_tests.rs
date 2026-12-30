use crate::{Ending, ListingError, MetFault, RunError, RunFault, StepFault, StopKind};
use cjin_cases::ToolFault;
use std::time::Instant;

fn missing() -> MetFault {
    MetFault { cause: "absent".into(), fault: ToolFault::new("tool-missing", "install"), met: Instant::now() }
}

#[test]
fn step_keeps_the_kind_of_input() {
    let met = missing();
    let stop = RunFault::Stopped(StopKind::Ended, "stop".into());
    for (name, actual, expected) in [
        ("tool", StepFault::from(met.clone()), StepFault::Tool(met)),
        ("stop", StepFault::from(stop.clone()), StepFault::Run(stop)),
        ("text", StepFault::from(String::from("4:x")), StepFault::Run(RunFault::Failed("4:x".into()))),
    ] {
        assert_eq!(actual, expected, "{name}");
    }
}

#[test]
fn listing_keeps_the_fault_and_its_time() {
    let met = missing();
    for (step, expected) in [
        (StepFault::Tool(met.clone()), ListingError::Pending {
            message: "absent".into(), faults: vec![met], stop: None, tracer_reason: None, tests: vec![], unkept: None,
        }),
        (StepFault::Run(RunFault::Stopped(StopKind::Refused, "stop".into())), ListingError::Pending {
            message: "stop".into(), faults: vec![], stop: Some(StopKind::Refused), tracer_reason: None, tests: vec![], unkept: None,
        }),
        (StepFault::Run(RunFault::Failed("4:x".into())), ListingError::Fatal("4:x".into())),
    ] {
        assert_eq!(ListingError::from(step.clone()), expected, "{step:?}");
    }
}

#[test]
fn run_keeps_the_fault_and_its_time() {
    let met = missing();
    for (step, expected) in [
        (StepFault::Tool(met.clone()), RunError::from(Ending::Fatal("absent".into())).with_fault(Some(met))),
        (StepFault::Run(RunFault::Stopped(StopKind::Bound, "stop".into())), RunError::from(Ending::Bounded {
            message: "stop".into(), stop: StopKind::Bound,
        })),
        (StepFault::Run(RunFault::Failed("4:x".into())), RunError::from(Ending::Fatal("4:x".into()))),
    ] {
        assert_eq!(RunError::from(step.clone()), expected, "{step:?}");
    }
}
