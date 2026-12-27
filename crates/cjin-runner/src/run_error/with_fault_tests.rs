// codechi:test zut
use crate::{Ending, MetFault, RunError};
use std::time::Instant;

#[test]
fn with_fault_appends_only_present_faults() {
    let met = Instant::now();
    let first = MetFault::new("cargo", "test", "wait failed", "internal", met);
    let second = MetFault::new("cargo", "test", "missing", "tool-missing", met);
    for (name, initial, fault, expected) in [
        ("empty", None, None, vec![]),
        ("one", None, Some(first.clone()), vec![first.clone()]),
        ("unchanged", Some(first.clone()), None, vec![first.clone()]),
        ("append", Some(first.clone()), Some(second.clone()), vec![first, second]),
    ] {
        let error = RunError::from(Ending::Partial).with_fault(initial).with_fault(fault);
        assert_eq!(error.faults, expected, "{name}");
    }
}
