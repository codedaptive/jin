// codechi:test zit
//! Trial 5 item 1: under `--within`, a Swift file's tests stay in one run, while another runner's untimed tests still
//! run alone.
use cjin_cases::{TestCase, TestKind};
use cjin_launch::Launch;
use cjin_report::Report;
use cjin_runner::TestRun;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use store_memory::Memory;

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
        input_gap: 0, outcome: "pass".into(), why: String::new(), output: String::new(),
        leftovers: vec![], duration_ms: 1, rows: vec![], group: None,
    }
}

#[test]
fn under_a_bound_a_swift_files_tests_run_together_and_a_pytest_files_untimed_tests_alone() {
    cjin_runner::bound_invocation(Instant::now() + Duration::from_secs(40));
    for (cases, runs) in [
        (["one", "two", "three", "four"].map(swift).to_vec(), vec![4]),
        (["one", "two"].map(pytest).to_vec(), vec![1, 1]),
    ] {
        let mut report = Report::default();
        let sizes = Mutex::new(Vec::new());
        Launch::default().run(&Memory::default(), "test", &cases, &mut report, 1, |_| true, |group| {
            sizes.lock().unwrap().push(group.len());
            Ok(group.iter().map(|_| passed()).collect())
        }).unwrap();
        assert_eq!(sizes.into_inner().unwrap(), runs);
        assert_eq!(report.ran.len(), cases.len());
    }
}
