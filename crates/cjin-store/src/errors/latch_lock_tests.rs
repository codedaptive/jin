// codechi:test zut
use super::{Latch, Unusable};

#[test]
fn latch_survives_a_poisoned_holder() {
    let latch = Latch::default();
    latch.mark_budget(Unusable::new("budget"));
    std::thread::scope(|scope| {
        let worker = scope.spawn(|| {
            let _guard = latch.lock();
            panic!("poison latch");
        });
        assert!(worker.join().is_err());
    });
    assert!(latch.state.is_poisoned());
    assert_eq!(latch.held(), Some(Unusable::new("budget")));
    latch.mark(Unusable::new("fault"));
    assert_eq!(latch.held(), Some(Unusable::new("fault")));
}
