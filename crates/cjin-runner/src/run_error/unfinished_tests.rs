// codechi:test zut
use crate::{Ending, MetFault, RunError, TestRun};

#[test]
fn unfinished_keeps_results_without_copying_the_fault() {
    let fault = MetFault::new("cargo", "cargo test", "wait failed", "internal", std::time::Instant::now());
    let clock = std::time::Instant::now();
    let run = TestRun {
        build_records: Default::default(),
        started: std::time::SystemTime::UNIX_EPOCH, started_monotonic: clock,
        ended_at: std::time::SystemTime::UNIX_EPOCH, ended_monotonic: clock,
        evidence: Default::default(),
        leftovers: vec![], input_gap: 0, outcome: "pass".into(), reason: None,
        fault: Some(fault.clone()), why: String::new(), output: String::new(), duration_ms: Some(1), file_duration_ms: None,
        rows: vec![], group: None, untracked: vec![],
    };
    for (input, expected) in [
        (vec![Some(run.clone()), None, Some(run.clone())], vec![Some(TestRun { fault: None, ..run.clone() }), None, Some(TestRun { fault: None, ..run.clone() })]),
        (vec![None], vec![None]),
    ] {
        assert_eq!(RunError::unfinished(fault.clone(), input), RunError::from(Ending::Unfinished {
            message: "cargo: cargo test: wait failed: no result; the next call runs it".into(),
        }).with_kept(expected).with_fault(Some(fault.clone())));
    }
}
