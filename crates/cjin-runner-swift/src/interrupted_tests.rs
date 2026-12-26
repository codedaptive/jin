// codechi:test zut
use super::interrupted;
use cjin_runner::{MetFault, RunError, TestRun, Waited};
use std::time::{Duration, Instant};

#[test]
fn a_bound_stop_keeps_finished_cases_and_only_a_wait_error_carries_a_fault() {
    let met = MetFault::new("swift", "swift test", "wait failed", "tool-failed", Instant::now());
    let kept = vec![Some(TestRun {
        outcome: "pass".into(), reason: None, why: String::new(), output: String::new(), duration_ms: 1,
        leftovers: vec![], input_gap: 0, rows: vec![], group: None, untracked: vec![],
    }), None];
    for (name, waited, by_bound, input_error, expected) in [
        ("wait error at the bound", Waited::Bound(met.clone()), true, None, Some(&met)),
        ("wait error past a shorter test limit", Waited::Bound(met.clone()), false, None, Some(&met)),
        ("coverage failed", Waited::Bound(met.clone()), true, Some(RunError::Fatal("coverage".into())), Some(&met)),
        ("inputs moved", Waited::Bound(met.clone()), false, Some(RunError::Pending {
            message: "inputs moved".into(), fault: None, tracer_fault: false, tree_changed: true,
            retry_on_change: None, reads: vec![],
        }), Some(&met)),
        ("ordinary bound", Waited::Limit, true, None, None),
    ] {
        let result = interrupted(waited, by_bound, "case-a", Duration::from_secs(2), Instant::now(), || input_error, || kept.clone());
        let Some(RunError::Bounded { message, stop, kept: actual, fault }) = result else { panic!("{name}: {result:?}") };
        assert_eq!(stop, cjin_runner::StopKind::Bound, "{name}");
        assert_eq!(actual, kept, "{name}");
        assert_eq!(fault.as_ref(), expected, "{name}");
        assert!(message.contains("case-a") && message.contains("--within") && !message.contains("wait failed"), "{name}");
    }
}
