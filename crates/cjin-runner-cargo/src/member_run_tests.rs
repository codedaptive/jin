use super::{member_run, TestRun};
use cjin_rows::{Reason, Row};

#[test]
fn grouped_member_run_reports_process_time_only_as_file_time() {
    let row = Row { kind: "kind".into(), name: "name".into(), hash: "hash".into() };
    let clock = std::time::Instant::now();
    let run = TestRun {
        started: std::time::SystemTime::UNIX_EPOCH, started_monotonic: clock,
        ended_at: std::time::SystemTime::UNIX_EPOCH, ended_monotonic: clock,
        evidence: Default::default(), build_records: Default::default(),
        leftovers: vec!["leftover".into()], input_gap: 2, outcome: "fail".into(), reason: Some(Reason::Reported),
        fault: Some(cjin_runner::MetFault::new("cargo", "cargo test", "wait failed", "internal", std::time::Instant::now())),
        why: "why".into(), output: "output".into(), duration_ms: None, file_duration_ms: None,
        rows: vec![row.clone()], group: Some(("group".into(), "key".into(), vec![row])), untracked: vec!["untracked".into()],
    };
    let mut failed = Vec::new();
    for (label, process_ms) in [("measured zero", Some(0)), ("missing", None)] {
        let checked = std::panic::catch_unwind(|| {
            let input = TestRun { duration_ms: process_ms, ..run.clone() };
            let expected = TestRun { duration_ms: None, file_duration_ms: process_ms, ..run.clone() };
            assert_eq!(member_run(&input, 2), expected, "{label}");
        });
        if checked.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "{failed:?}");
}
