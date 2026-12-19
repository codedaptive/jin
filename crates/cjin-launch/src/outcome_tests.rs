// codechi:test zut
use super::outcome::Left;
use cjin_cases::{TestCase, TestKind};
use cjin_report::Report;
use cjin_runner::{told_to_stop, RunError};
use std::sync::OnceLock;
use store_memory::Memory;

#[test]
fn take_counts_a_run_ended_by_a_stop_and_keeps_no_result() {
    let case = TestCase { id: "p:a.py::t".into(), runner: "p".into(), kind: TestKind::Pytest { node: "a.py::t".into() } };
    let stopped = told_to_stop(&case.id);
    for (label, error, told, kept, ended, failed) in [
        ("a test run the stop ended", RunError::Bounded { message: stopped.clone(), kept: vec![None] }, true, true, 1, false),
        ("a build the stop ended", RunError::Fatal(stopped.clone()), true, true, 1, false),
        ("a build that failed", RunError::Fatal("cargo build exited with exit status: 101".into()), true, false, 0, true),
        ("a build quoting a stop", RunError::Fatal(format!("Cargo build failed: {stopped}")), false, false, 0, true),
    ] {
        let mut left = Left { told: if told { || true } else { || false }, ..Left::default() };
        let mut report = Report::default();
        let taken = left.take(&Memory::default(), &case, &[], Some(Err(error)), &mut report, &OnceLock::new());
        assert_eq!(taken.is_err(), failed, "{label}");
        assert!(matches!(taken, Ok(None) | Err(())), "{label}");
        assert_eq!(left.stopped, ended, "{label}");
        assert_eq!(left.result.is_err(), failed, "{label}");
        assert_eq!(report.pending.len(), 1, "{label}");
        assert_eq!(report.findings.contains(&stopped), kept, "{label}");
    }
}
