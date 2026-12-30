// codechi:test zit
use cjin_cases::{TestCase, TestKind};
use cjin_launch::Launch;
use cjin_report::Report;
use cjin_rows::{Row, LIST, WT};
use cjin_runner::{Ending, RunError, StopKind, TestRun};
use cjin_store::{History, Observations};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::OnceLock;
use std::time::Instant;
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
                started: std::time::UNIX_EPOCH, started_monotonic: Instant::now() - std::time::Duration::from_secs(20),
                ended_at: std::time::UNIX_EPOCH, ended_monotonic: Instant::now() - std::time::Duration::from_secs(10), evidence: Default::default(), build_records: Default::default(),
                reason: None,
                input_gap: 0, outcome: "fail".into(), why: String::new(),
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
        let kept_end = error.kept.iter().flatten().next().map(|run| run.ended_monotonic);
        let before = Instant::now();
        launch.run(&db, &db, "host", &units, &mut report, 1, &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed), |_| (".".to_string(), None), |_| {
            calls.fetch_add(1, Ordering::SeqCst);
            Err(error.clone())
        }).unwrap();
        let after = Instant::now();
        assert_eq!(launch.read_left_out.iter().map(|(case, path, _)| (case.clone(), path.clone())).collect::<Vec<_>>(), expected_left_out, "{label}");
        assert!(launch.read_left_out.iter().all(|(_, _, at)| match kept_end {
            Some(end) => *at == end,
            None => before <= *at && *at <= after,
        }), "{label}");
        if let Some(end) = kept_end {
            let stop = end + std::time::Duration::from_secs(1);
            assert!(end < stop && stop < before, "{label}");
            for (_, _, at) in &launch.read_left_out {
                assert!(*at < stop, "{label}");
            }
        }
        if let [first, second] = launch.read_left_out.as_slice() {
            assert_eq!(first.2, second.2, "{label}");
        }
        assert_eq!(report.pending, expected_pending, "{label}");
        assert!(report.ran.is_empty(), "{label}");
        assert!(db.observations_of(&ids).unwrap().is_empty(), "{label}");
        assert!(db.pending_of(&ids).unwrap().is_empty(), "{label}");
        assert_eq!(report.findings, expected_findings, "{label}");
        assert_eq!(report.refusal, None, "{label}");
        assert_eq!(calls.load(Ordering::SeqCst), expected_calls, "{label}");
    }
}

#[test]
fn run_keeps_each_refused_unit_moment_when_a_later_unit_stops() {
    let [a, b, c] = ["A", "B", "C"].map(|name| TestCase {
        id: format!("p:{name}.py::test_one"), runner: "p".into(),
        kind: TestKind::Pytest { node: format!("{name}.py::test_one") },
    });
    let units = vec![(a.clone(), vec![]), (b.clone(), vec![]), (c.clone(), vec![])];
    let mut launch = Launch { left_out: BTreeSet::from(["left/out.rs".into()]), files: files_of(&units), ..Launch::default() };
    let mut report = Report::default();
    let calls = AtomicUsize::new(0);
    let mark = OnceLock::new();
    let db = Memory::default();
    let _ = launch.run(&db, &db, "host", &units, &mut report, 1,
        &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
        |_| (".".to_string(), None), |_| {
            match calls.fetch_add(1, Ordering::SeqCst) {
                call @ (0 | 1) => {
                    if call == 1 { mark.set(Instant::now()).unwrap(); }
                    Err(RunError::from(Ending::Pending {
                        message: "refused".into(), fault: None, tracer_fault: false, unkept: None,
                        retry_on_change: None, reads: vec![Row::new(WT, "left/out.rs", "hash")],
                    }))
                }
                2 => Err(RunError::from(Ending::Bounded {
                    message: "bound message".into(), stop: StopKind::Bound,
                }).with_kept(vec![None])),
                _ => panic!("unexpected run call"),
            }
        });
    assert_eq!(launch.read_left_out.iter().map(|(case, path, _)| (case.clone(), path.clone())).collect::<Vec<_>>(),
        vec![(a, "left/out.rs".into()), (b, "left/out.rs".into())]);
    let mark = *mark.get().unwrap();
    assert!(launch.read_left_out[0].2 <= mark);
    assert!(mark <= launch.read_left_out[1].2);
    assert_eq!(launch.stopped, 1);
    assert_eq!(report.pending, vec![(c, vec![])]);
}
