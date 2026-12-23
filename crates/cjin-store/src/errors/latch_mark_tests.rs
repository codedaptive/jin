// codechi:test zut
use super::{Latch, Unusable};

#[test]
fn mark() {
    for budget in [false, true] {
        let latch = Latch::default();
        if budget {
            latch.mark_budget(Unusable::new("miss"));
        }
        for reason in ["first", "second"] {
            assert_eq!(latch.mark(Unusable::new(reason)).reason, "first", "{budget} {reason}");
            assert_eq!(latch.held(), Some(Unusable::new("first")), "{budget} {reason}");
        }
    }
}
