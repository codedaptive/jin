// codechi:test zut
use crate::{failure::Failure, outcome::Left};
use cjin_cases::{TestCase, TestKind, ToolFault};
use cjin_report::Report;
use cjin_runner::{Ending, MetFault, RunError};
use std::time::{Duration, Instant};

#[test]
fn a_fatal_keeps_the_moment_it_was_met_and_global_faults_end_publication() {
    let case = TestCase { id: "p:t".into(), runner: "p".into(), kind: TestKind::Pytest { node: "t".into() } };
    let returned = Instant::now() - Duration::from_secs(2);
    let met = Instant::now() - Duration::from_secs(1);
    let text = ToolFault::internal().error("runner failed");
    let fault = MetFault::new("pytest", "pytest", "wait failed", "tool-failed", met);
    let (no_temp, cause) = ToolFault::no_temp_folder(std::path::Path::new("/tmp/x"), &std::io::Error::other("denied"));
    let no_temp_line = no_temp.error(&cause);
    let store = ToolFault::new("store-not-ready", "The same command once the store is ready; if it stays slow, cjin prune first");
    let store_line = store.error("store unusable for this call: read failed");
    for (label, error, expected, every) in [
        ("its met fault's moment", RunError::from(Ending::Fatal("x".into())).with_fault(Some(fault.clone())),
            Failure { line: fault.fault.error(&fault.cause), at: Some(met), fault: Some(fault.fault.clone()) }, false),
        ("the moment the runner handed it back", RunError::from(Ending::Fatal(text.clone())),
            Failure { line: text.clone(), at: Some(returned), fault: Some(ToolFault::internal()) }, false),
        ("no temp folder", RunError::from(Ending::Fatal(no_temp_line.clone())),
            Failure { line: no_temp_line.clone(), at: Some(returned), fault: Some(no_temp.clone()) }, true),
        ("store not ready", RunError::from(Ending::Fatal(store_line.clone())),
            Failure { line: store_line.clone(), at: Some(returned), fault: Some(store.clone()) }, true),
    ] {
        let mut left = Left::default();
        left.returned.lock().unwrap().insert(case.id.clone(), returned);
        let taken = left.take_fatal(&case, error, &mut Report::default());
        if every {
            assert_eq!(taken, Err(()), "{label}");
            assert_eq!(left.result, Err(expected), "{label}");
            assert!(left.scoped.is_empty(), "{label}");
        } else {
            assert_eq!(taken, Ok(None), "{label}");
            assert_eq!(left.result, Ok(()), "{label}");
            assert_eq!(left.scoped, vec![expected], "{label}");
        }
    }
}

#[test]
fn take_fatal_keeps_a_failed_build() {
    let case = TestCase { id: "p:t".into(), runner: "p".into(), kind: TestKind::Pytest { node: "t".into() } };
    let mut left = Left::default();
    let mut report = Report::default();
    for line in ["1:Cargo build failed", "1:Cargo build failed in another root"] {
        assert_eq!(left.take_fatal(&case, RunError::from(Ending::Fatal(line.into())), &mut report), Ok(None));
    }
    assert_eq!(left.build_failed.as_deref(), Some("1:Cargo build failed"));
    assert_eq!(report.findings, ["Cargo build failed in another root"]);
    assert!(left.scoped.is_empty());
    assert_eq!(left.result, Ok(()));
}

#[test]
fn take_reports_a_finished_run_from_a_fatal() {
    let case = TestCase { id: "p:t".into(), runner: "p".into(), kind: TestKind::Pytest { node: "t".into() } };
    let run = cjin_runner::TestRun {
        started: std::time::UNIX_EPOCH, started_monotonic: Instant::now(),
        ended_at: std::time::UNIX_EPOCH, ended_monotonic: Instant::now(), evidence: Default::default(), build_records: Default::default(),
        reason: None, input_gap: 0, outcome: "pass".into(), why: String::new(), output: String::new(),
        leftovers: vec![], duration_ms: Some(1), file_duration_ms: None, rows: vec![], group: None, untracked: vec![], fault: None,
    };
    for (line, every) in [
        ("4:runner failed\ntool fault: internal; slower path: x", false),
        ("4:store unusable for this call: read failed\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first", true),
    ] {
        let mut left = Left::default();
        let mut report = Report::default();
        let error = RunError::from(Ending::Fatal(line.into())).with_kept(vec![Some(run.clone())]);
        let result = left.take(&store_memory::Memory::default(), &case, &[], Some(Err(error)), &mut report,
            (&crate::latch::Latch::default(), &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed)));
        assert_eq!(result, Ok(Some(run.clone())), "{line}");
        assert!(report.pending.is_empty(), "{line}");
        assert_eq!(left.result.is_err(), every, "{line}");
        assert_eq!(left.scoped.len(), usize::from(!every), "{line}");
    }
}
