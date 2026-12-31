// codechi:test zut
use crate::stop_met::StopMet;
use cjin_runner::{RunFault, StopKind::*};

#[test]
fn the_first_stop_met_stands() {
    for (first, first_message, next, next_message, expected, message) in [
        (Bound, Some("first"), Some(Bound), Some("next"), Bound, "first"),
        (Bound, Some("first"), Some(Refused), Some("next"), Bound, "first"),
        (Bound, Some("first"), Some(Ended), Some("next"), Bound, "first"),
        (Ended, Some("first"), Some(Refused), Some("next"), Ended, "first"),
        (Refused, Some("first"), Some(Ended), Some("next"), Refused, "first"),
        (Ended, Some("first"), Some(Bound), Some("next"), Ended, "first"),
        (PassedOver, Some("first"), Some(Bound), Some("next"), Bound, "next"),
        (Bound, Some("first"), Some(PassedOver), Some("next"), Bound, "first"),
        (PassedOver, Some("first"), Some(PassedOver), Some("next"), PassedOver, "first"),
        (PassedOver, None, None, None, PassedOver, "the time left did not fit the tests left"),
        (Bound, None, None, None, Bound, "the bound passed before the next test run could start"),
    ] {
        let met = StopMet::default();
        met.record(first, first_message);
        if let Some(next) = next {
            met.record(next, next_message);
        }
        assert_eq!(met.kind(), Some(expected));
        assert_eq!(met.fault(expected), RunFault::Stopped(expected, message.into()));
    }
}
