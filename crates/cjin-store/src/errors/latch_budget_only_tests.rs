// codechi:test zut
use super::Latch;
use crate::Unusable;

#[test]
fn budget_only() {
    let latch = Latch::default();
    assert!(!latch.budget_only());
    type Mark = fn(&Latch, Unusable) -> Unusable;
    let cases: [(Mark, bool); 2] = [(Latch::mark_budget, true), (Latch::mark, false)];
    for (mark, expected) in cases {
        mark(&latch, Unusable::new("same reason"));
        assert_eq!(latch.budget_only(), expected);
    }
}
