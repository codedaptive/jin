use super::*;
use cjin_runner::StopKind;

#[test]
fn listing_pending_keeps_the_message_and_the_stop_kind() {
    for (fault, expected) in [
        (RunFault::Failed("no scratch".into()), ("no scratch", None)),
        (RunFault::Stopped(StopKind::Ended, "told".into()), ("told", Some(StopKind::Ended))),
        (RunFault::Stopped(StopKind::Bound, "bound".into()), ("bound", Some(StopKind::Bound))),
    ] {
        let error = listing_pending(fault);
        let ListingError::Pending { message, stop, tracer_fault: false, tests, fault: None } = &error else { panic!("{error:?}") };
        assert_eq!((message.as_str(), *stop), expected);
        assert!(tests.is_empty(), "{tests:?}");
    }
}
