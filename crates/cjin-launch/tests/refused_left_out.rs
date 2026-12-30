// codechi:test zit
use cjin_cases::{TestCase, TestKind};
use cjin_launch::Launch;
use cjin_report::Report;
use cjin_rows::{Row, LIST, WT};
use cjin_runner::{Ending, RunError, TestRun};
use cjin_store::{History, Observations};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use store_memory::Memory;

#[path = "support/files_of.rs"]
mod files_of;
use files_of::files_of;

#[test]
fn run_names_every_test_of_a_refused_unit_that_read_left_out() {
    let [a, b] = ["A", "B"].map(|name| TestCase {
        id: format!("p:pair.py::{name}"), runner: "p".into(),
        kind: TestKind::Pytest { node: format!("pair.py::{name}") },
    });
    let pending = |kind, path, retry_on_change| RunError::from(Ending::Pending {
        message: "refused".into(), fault: None, tracer_fault: false, unkept: None,
        retry_on_change, reads: vec![Row::new(kind, path, "hash")],
    });
    for (label, cases, folders, error, expected_left_out, expected_pending, expected_calls, expected_findings) in [
        ("pending file", vec![a.clone(), b.clone()], BTreeSet::new(),
            pending(WT, "left/out.rs", None),
            vec![(a.clone(), "left/out.rs".into()), (b.clone(), "left/out.rs".into())], vec![], 1, vec![]),
        ("pending folder listing", vec![a.clone(), b.clone()], BTreeSet::from(["left".into()]),
            pending(LIST, "left", None),
            vec![(a.clone(), "left".into()), (b.clone(), "left".into())], vec![], 1, vec![]),
        ("partial failure", vec![a.clone(), b.clone()], BTreeSet::new(),
            RunError::from(Ending::Partial).with_kept(vec![Some(TestRun {
                started: std::time::UNIX_EPOCH, started_monotonic: std::time::Instant::now(),
                ended_at: std::time::UNIX_EPOCH, ended_monotonic: std::time::Instant::now(), evidence: Default::default(), build_records: Default::default(),
                reason: None,
                leftovers: vec![], input_gap: 0, outcome: "fail".into(), why: String::new(),
                output: "failed".into(), duration_ms: Some(1), file_duration_ms: None, rows: vec![Row::new(WT, "left/out.rs", "hash")], group: None,
                untracked: Vec::new(), fault: None,
            }), None]),
            vec![(a.clone(), "left/out.rs".into()), (b.clone(), "left/out.rs".into())], vec![], 1, vec![]),
        ("kept read", vec![a.clone(), b.clone()], BTreeSet::new(),
            pending(WT, "kept.rs", None), vec![], vec![(a.clone(), vec![]), (b.clone(), vec![])], 3, vec!["refused".to_string()]),
        ("retryable pending", vec![a.clone()], BTreeSet::new(),
            pending(WT, "left/out.rs", Some(vec![Row::new(WT, "retry.rs", "hash")])),
            vec![(a.clone(), "left/out.rs".into())], vec![], 1, vec![]),
    ] {
        let mut launch = Launch {
            left_out: BTreeSet::from(["left/out.rs".into()]), left_out_folders: folders, ..Launch::default()
        };
        let db = Memory::default();
        let mut report = Report::default();
        let calls = AtomicUsize::new(0);
        let ids: Vec<_> = cases.iter().map(|case| case.id.clone()).collect();
        let units: Vec<_> = cases.into_iter().map(|case| (case, vec![])).collect();
        launch.files = files_of(&units);
        launch.run(&db, &db, "host", &units, &mut report, 1, &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed), |_| (".".to_string(), None), |_| {
            calls.fetch_add(1, Ordering::SeqCst);
            Err(error.clone())
        }).unwrap();
        assert_eq!(launch.read_left_out, expected_left_out, "{label}");
        assert_eq!(report.pending, expected_pending, "{label}");
        assert!(report.ran.is_empty(), "{label}");
        assert!(db.observations_of(&ids).unwrap().is_empty(), "{label}");
        assert!(db.pending_of(&ids).unwrap().is_empty(), "{label}");
        assert_eq!(report.findings, expected_findings, "{label}");
        assert_eq!(report.refusal, None, "{label}");
        assert_eq!(calls.load(Ordering::SeqCst), expected_calls, "{label}");
    }
}
