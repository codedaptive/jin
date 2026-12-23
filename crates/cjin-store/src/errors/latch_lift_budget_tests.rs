// codechi:test zut
use super::Latch;
use crate::Unusable;

#[test]
fn lift_budget() {
    let latch = Latch::default();
    latch.mark_budget(Unusable::new("miss"));
    for expected in [true, false] {
        assert_eq!(latch.lift_budget(), expected);
        assert_eq!(latch.held(), None);
    }
    latch.mark(Unusable::new("fault"));
    assert!(!latch.lift_budget());
    assert_eq!(latch.held(), Some(Unusable::new("fault")));
}
