// codechi:test zut
use crate::StopKind;

#[test]
fn a_stop_kind_is_real_unless_it_is_a_told_or_bound_ending() {
    for (kind, expected) in [
        (StopKind::Told, false),
        (StopKind::Bound, false),
        (StopKind::PassedOver, false),
        (StopKind::NotProven, true),
        (StopKind::Listing, true),
        (StopKind::Failed, true),
        (StopKind::Disputed, true),
    ] {
        assert_eq!(kind.is_real(), expected, "{kind:?}");
    }
}
