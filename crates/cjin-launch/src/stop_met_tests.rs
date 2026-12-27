// codechi:test zut
use crate::launch_end::LaunchEnd::{PassedOver, Stopped};
use crate::stop_met::StopMet;
use cjin_runner::{RunFault, StopKind::*};

#[test]
fn the_first_stop_met_stands() {
    for (first, first_message, next, next_message, expected, fault_kind, message) in [
        (Stopped(Bound), Some("first"), Some(Stopped(Bound)), Some("next"), Stopped(Bound), Bound, "first"),
        (Stopped(Bound), Some("first"), Some(Stopped(Refused)), Some("next"), Stopped(Bound), Bound, "first"),
        (Stopped(Bound), Some("first"), Some(Stopped(Ended)), Some("next"), Stopped(Bound), Bound, "first"),
        (Stopped(Ended), Some("first"), Some(Stopped(Refused)), Some("next"), Stopped(Ended), Ended, "first"),
        (Stopped(Refused), Some("first"), Some(Stopped(Ended)), Some("next"), Stopped(Refused), Refused, "first"),
        (Stopped(Ended), Some("first"), Some(Stopped(Bound)), Some("next"), Stopped(Ended), Ended, "first"),
        (PassedOver, Some("first"), Some(Stopped(Bound)), Some("next"), Stopped(Bound), Bound, "next"),
        (Stopped(Bound), Some("first"), Some(PassedOver), Some("next"), Stopped(Bound), Bound, "first"),
        (PassedOver, Some("first"), Some(PassedOver), Some("next"), PassedOver, Bound, "first"),
        (PassedOver, None, None, None, PassedOver, Bound, "the time left did not fit the tests left"),
        (Stopped(Bound), None, None, None, Stopped(Bound), Bound, "the bound passed before the next test run could start"),
    ] {
        let met = StopMet::default();
        met.record(first, first_message);
        if let Some(next) = next {
            met.record(next, next_message);
        }
        assert_eq!(met.kind(), Some(expected));
        assert_eq!(met.fault(expected), RunFault::Stopped(fault_kind, message.into()));
    }
}
