// codechi:test zut
use crate::StopKind;

#[test]
fn a_stop_kind_is_an_ending_only_when_it_is_told_or_bound() {
    for (kind, expected) in [
        (StopKind::Told, true),
        (StopKind::Bound, true),
        (StopKind::PassedOver, true),
        (StopKind::NotProven, false),
        (StopKind::Listing, false),
        (StopKind::Failed, false),
        (StopKind::Disputed, false),
    ] {
        assert_eq!(kind.is_ending(), expected, "{kind:?}");
    }
}
