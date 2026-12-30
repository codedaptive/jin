// codechi:test zit
use cjin_cases::{TestCase, TestKind};
use cjin_launch::Launch;
use cjin_report::Report;
use cjin_runner::TestRun;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use store_memory::Memory;

#[path = "support/files_of.rs"]
mod files_of;
use files_of::files_of;

fn swift(name: &str) -> (TestCase, Vec<String>) {
    let node = format!("Tests/CoreTests/MathTests.swift::CoreTests/{name}()");
    (TestCase { id: format!("sw:{node}"), runner: "sw".into(), kind: TestKind::Swift { node } }, vec![])
}

fn pytest(name: &str) -> (TestCase, Vec<String>) {
    let node = format!("tests/test_a.py::{name}");
    (TestCase { id: format!("py:{node}"), runner: "py".into(), kind: TestKind::Pytest { node } }, vec![])
}

fn passed() -> TestRun {
    TestRun {
        started: std::time::UNIX_EPOCH, started_monotonic: Instant::now(),
        ended_at: std::time::UNIX_EPOCH, ended_monotonic: Instant::now(), evidence: Default::default(), build_records: Default::default(),
        reason: None, input_gap: 0, outcome: "pass".into(), why: String::new(), output: String::new(),
        leftovers: vec![], duration_ms: Some(1), file_duration_ms: None, rows: vec![], group: None,
        untracked: Vec::new(), fault: None,
    }
}

#[test]
fn r91_under_a_bound_a_files_untimed_tests_run_together_for_every_runner() {
    cjin_runner::bound_invocation(Instant::now() + Duration::from_secs(40));
    for (cases, runs) in [
        (["one", "two", "three", "four"].map(swift).to_vec(), vec![4]),
        (["one", "two", "three"].map(pytest).to_vec(), vec![3]),
    ] {
        let mut report = Report::default();
        let sizes = Mutex::new(Vec::new());
        let db = Memory::default();
        Launch { files: files_of(&cases), ..Launch::default() }.run(&db, &db, "test", &cases, &mut report, 1, &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed), |_| (".".to_string(), None), |group| {
            sizes.lock().unwrap().push(group.len());
            Ok(group.iter().map(|_| passed()).collect())
        }).unwrap();
        assert_eq!(sizes.into_inner().unwrap(), runs);
        assert_eq!(report.ran.len(), cases.len());
    }
}
