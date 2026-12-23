// codechi:test zut
use super::{Memory, Unusable};

#[test]
fn only_a_fault_stops_access_after_stop() {
    let budget = Memory::default();
    budget.2.mark_budget(Unusable::new("spent"));
    let fault = Memory::default();
    fault.2.mark(Unusable::new("broken"));
    for (case, store, expected) in [
        ("budget", budget, Ok(())),
        ("fault", fault, Err("store unusable for this call: broken".to_string())),
        ("clear", Memory::default(), Ok(())),
    ] {
        let mut ran = false;
        let result = store.access_after_stop("prune", |_| { ran = true; Ok(()) });
        assert_eq!(ran, expected.is_ok(), "{case}");
        assert_eq!(result, expected, "{case}");
    }
}
