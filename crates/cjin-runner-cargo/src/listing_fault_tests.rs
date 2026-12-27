use super::listing_fault::listing_fault;
use cjin_runner::{ListingError, RunFault, StopKind};

#[test]
fn listing_fault_keeps_tests_and_stop_kind() {
    let rows = [
        (RunFault::Failed("broken".into()), vec!["r:a".into(), "r:b".into()],
            ("broken", false, vec!["r:a", "r:b"], None)),
        (RunFault::Stopped(StopKind::Bound, "bound".into()), vec!["r:a".into()],
            ("bound", false, vec!["r:a"], Some(StopKind::Bound))),
        (RunFault::Stopped(StopKind::Ended, "ended".into()), vec!["r:a".into()],
            ("ended", false, vec!["r:a"], Some(StopKind::Ended))),
    ];
    for (fault, listed, expected) in rows {
        let ListingError::Pending { message, tracer_fault, tests, stop, changed: None, fault: None } = listing_fault(fault.into(), listed) else {
            panic!("expected pending for {}", expected.0);
        };
        assert_eq!((message.as_str(), tracer_fault, tests.iter().map(String::as_str).collect::<Vec<_>>(), stop), expected);
    }
}
