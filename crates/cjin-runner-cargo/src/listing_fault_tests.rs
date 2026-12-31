use super::listing_fault::listing_fault;
use cjin_runner::{ListingError, MetFault, RunFault, StepFault, StopKind};

#[test]
fn listing_fault_stops_a_failure_and_keeps_tests_and_stop_kind() {
    let met = MetFault {
        fault: cjin_cases::ToolFault::internal(), cause: "1:no list".into(), met: std::time::Instant::now(),
    };
    let pending = |message: &str, tests: Vec<String>, stop| ListingError::Pending {
        message: message.into(), tracer_reason: None, tests, stop, faults: vec![], unkept: None,
    };
    let rows = [
        ("failed", RunFault::Failed("broken".into()).into(), vec!["r:a".into(), "r:b".into()],
            ListingError::Fatal("broken".into())),
        ("bound", RunFault::Stopped(StopKind::Bound, "bound".into()).into(), vec!["r:a".into()],
            pending("bound", vec!["r:a".into()], Some(StopKind::Bound))),
        ("ended", RunFault::Stopped(StopKind::Ended, "ended".into()).into(), vec!["r:a".into()],
            pending("ended", vec!["r:a".into()], Some(StopKind::Ended))),
        ("tool", StepFault::Tool(met.clone()), vec!["r:a".into()],
            ListingError::Pending { message: "1:no list".into(), tracer_reason: None, tests: vec![], stop: None, faults: vec![met], unkept: None }),
    ];
    for (name, fault, listed, expected) in rows {
        assert_eq!(listing_fault(fault, listed), expected, "{name}");
    }
}
