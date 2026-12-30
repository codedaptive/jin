// codechi:test zut
use super::fatal_batch;
use cjin_runner::{Ending, RunError, TestRun};

#[test]
fn fatal_batch_rows() {
    let started_monotonic = std::time::Instant::now();
    let run = |outcome: &str| TestRun {
        started: std::time::UNIX_EPOCH, started_monotonic, ended_at: std::time::UNIX_EPOCH, ended_monotonic: started_monotonic, evidence: Default::default(), build_records: Default::default(),
        reason: None, input_gap: 0, outcome: outcome.into(), why: String::new(), output: String::new(),
        leftovers: vec![], duration_ms: Some(1), file_duration_ms: None, rows: vec![], group: None, untracked: vec![], fault: None,
    };
    let fatal = || RunError::from(Ending::Fatal("lost".into()));
    for (label, from, error, expected) in [
        ("empty", 2, fatal(), vec![(2, Some(Err(fatal())))]),
        ("finished and pending", 1, fatal().with_kept(vec![Some(run("pass")), None, Some(run("fail"))]),
            vec![(1, Some(Err(fatal().with_kept(vec![Some(run("pass"))])))), (3, Some(Ok(run("fail"))))]),
        ("first pending", 0, fatal().with_kept(vec![None, Some(run("pass"))]),
            vec![(0, Some(Err(fatal().with_kept(vec![None])))), (1, Some(Ok(run("pass"))))]),
    ] {
        assert_eq!(fatal_batch(from, error), expected, "{label}");
    }
}
