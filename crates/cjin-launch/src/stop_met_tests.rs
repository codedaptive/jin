// codechi:test zut
use crate::stop_met::StopMet;
use cjin_runner::{RunFault, StopKind::*};

#[test]
fn the_first_stop_met_stands() {
    for (first, next, expected, message) in [
        (Bound, Bound, Bound, "first"),
        (Bound, Refused, Bound, "first"),
        (Bound, Ended, Bound, "first"),
        (Ended, Refused, Ended, "first"),
        (Refused, Ended, Refused, "first"),
        (Ended, Bound, Ended, "first"),
    ] {
        let met = StopMet::default();
        met.record(first, Some("first"));
        met.record(next, Some("next"));
        assert_eq!(met.kind(), Some(expected));
        assert_eq!(met.fault(expected), RunFault::Stopped(expected, message.into()));
    }
}
