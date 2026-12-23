// codechi:test zut
use super::{Latch, Unusable};

#[test]
fn held() {
    let latch = Latch::default();
    assert_eq!(latch.held(), None);
    latch.mark_budget(Unusable::new("budget"));
    for expected in ["budget", "fault"] {
        assert_eq!(latch.held(), Some(Unusable::new(expected)), "{expected}");
        latch.mark(Unusable::new("fault"));
    }
}
