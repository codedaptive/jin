// codechi:test zut
use super::Latch;

#[test]
fn default() {
    let latch = Latch::default();
    assert_eq!(latch.held(), None);
    assert!(!latch.budget_only());
}
