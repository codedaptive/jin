// codechi:test zut
use super::{Latch, Unusable};

#[test]
fn mark_budget() {
    for (fault, expected) in [(false, "first"), (true, "fault")] {
        let latch = Latch::default();
        if fault {
            latch.mark(Unusable::new("fault"));
        }
        for reason in ["first", "second"] {
            assert_eq!(latch.mark_budget(Unusable::new(reason)).reason, expected, "{fault} {reason}");
            assert_eq!(latch.held(), Some(Unusable::new(expected)), "{fault} {reason}");
        }
    }
}
