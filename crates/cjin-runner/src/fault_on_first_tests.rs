// codechi:test zut
use super::fault_on_first;
use crate::{MetFault, TestRun};
use std::time::Instant;

#[test]
fn fault_on_first_attaches_or_retains_the_fault() {
    let fault = MetFault::new("cargo", "cargo test", "wait failed", "internal", Instant::now());
    let clock = Instant::now();
    let a = TestRun {
        build_records: Default::default(),
        started: std::time::SystemTime::UNIX_EPOCH, started_monotonic: clock,
        ended_at: std::time::SystemTime::UNIX_EPOCH, ended_monotonic: clock,
        evidence: Default::default(),
        leftovers: vec![], input_gap: 0, outcome: "fail".into(), reason: None,
        fault: None, why: String::new(), output: "a".into(), duration_ms: Some(1), file_duration_ms: None,
        rows: vec![], group: None, untracked: vec![],
    };
    let mut b = a.clone();
    b.output = "b".into();
    let mut with_fault = a.clone();
    with_fault.fault = Some(fault.clone());
    let mut failed = Vec::new();
    for (label, mut kept, mut fault, expected, remaining) in [
        ("first present", vec![None, Some(a.clone()), Some(b.clone())], Some(fault.clone()),
            vec![None, Some(with_fault), Some(b)], None),
        ("none present", vec![None, None], Some(fault.clone()), vec![None, None], Some(fault.clone())),
        ("no fault", vec![Some(a.clone())], None, vec![Some(a)], None),
    ] {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            fault_on_first(&mut kept, &mut fault);
            assert_eq!(kept, expected);
            assert_eq!(fault, remaining);
        }));
        if result.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
