use super::{Latch, Unusable};

#[test]
fn mark_budget() {
    for (fault, expected, budget) in [(false, "first", true), (true, "fault", false)] {
        let latch = Latch::default();
        if fault {
            latch.mark(Unusable::new("fault"));
        }
        for reason in ["first", "second"] {
            assert_eq!(latch.mark_budget(Unusable::new(reason)).reason, expected, "{fault} {reason}");
            assert_eq!(latch.held(), Some(Unusable::new(expected)), "{fault} {reason}");
            assert_eq!(latch.budget_only(), budget);
        }
    }
}
