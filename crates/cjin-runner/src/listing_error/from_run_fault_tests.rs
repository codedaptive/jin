use crate::{ListingError, RunFault, StopKind};

#[test]
fn only_typed_stops_leave_listings_pending() {
    for stop in [StopKind::Refused, StopKind::Ended, StopKind::Bound] {
        let error = ListingError::from(RunFault::Stopped(stop, "x".into()));
        assert!(matches!(error, ListingError::Pending { ref message, tracer_reason: None, unkept: None, ref tests, stop: Some(k), ref faults }
            if k == stop && message == "x" && tests.is_empty() && faults.is_empty()), "{error:?}");
    }
    let text = crate::told_to_stop("x");
    let failed = ListingError::from(RunFault::Failed(text.clone()));
    assert!(matches!(failed, ListingError::Fatal(message) if message == text));
}
