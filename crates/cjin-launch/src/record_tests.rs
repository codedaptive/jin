// codechi:test zut
use super::*;
use cjin_cases::TestKind;
use cjin_rows::{Reason, Row, CLAIM, LIST, STAT, WT};
use std::time::{Instant, UNIX_EPOCH};
use store_memory::Memory;

#[test]
fn saved_preserves_measured_and_unmeasured_duration() {
    let case = TestCase {
        id: "p:pair.py::A".into(), runner: "p".into(),
        kind: TestKind::Pytest { node: "pair.py::A".into() },
    };
    for (duration, file_duration, expected) in [
        (None, Some(12000), None),
        (Some(0), None, Some(0)),
        (Some(1500), None, Some(1500)),
    ] {
        let done = Completed { case: &case, why: &[], tests_left: vec![], run: TestRun {
            started: UNIX_EPOCH, started_monotonic: Instant::now(), ended_at: UNIX_EPOCH, ended_monotonic: Instant::now(), evidence: Default::default(), build_records: Default::default(),
            reason: None, input_gap: 0, outcome: "pass".into(), why: String::new(), output: String::new(),
            duration_ms: duration, file_duration_ms: file_duration,
            rows: vec![], group: None, untracked: Vec::new(), fault: None,
        } };
        assert_eq!(done.saved("host", "key").duration_ms, expected);
    }
}

#[test]
fn record_keeps_and_reports_each_run_with_its_reason_except_for_left_out_reads() {
    let [a, b] = ["A", "B"].map(|name| TestCase {
        id: format!("p:pair.py::{name}"), runner: "p".into(),
        kind: TestKind::Pytest { node: format!("pair.py::{name}") },
    });
    let ids = [a.id.clone(), b.id.clone()];
    let dropped = vec![(a.clone(), "left/out.rs".into()), (b.clone(), "left/out.rs".into())];
    let folder_drop = vec![(a.clone(), "left".into()), (b.clone(), "left".into())];
    let sparse = BTreeSet::from(["left/out.rs".to_string()]);
    let folders = BTreeSet::from(["left".to_string()]);
    for (label, left_out, left_out_folders, kind, name, outcome, grouped, saved, expected, output, reason, shown, reported_outcome) in [
        ("worktree", sparse.clone(), BTreeSet::new(), WT, "left/out.rs", "pass", false, 0, &dropped, "", None, None, "pass"),
        ("failed open", sparse.clone(), BTreeSet::new(), WT, "left/out.rs", "fail", false, 0, &dropped, "", None, None, "fail"),
        ("stat", sparse.clone(), BTreeSet::new(), STAT, "left/out.rs", "pass", false, 0, &dropped, "", None, None, "pass"),
        ("listing", sparse.clone(), BTreeSet::new(), LIST, "left/out.rs", "fail", false, 0, &dropped, "", None, None, "fail"),
        ("listing a left-out folder", sparse.clone(), folders.clone(), LIST, "left", "fail", false, 0, &folder_drop, "", None, None, "fail"),
        ("stat of a left-out folder", sparse.clone(), folders.clone(), STAT, "left", "pass", false, 0, &folder_drop, "", None, None, "pass"),
        ("untyped read of a left-out folder", sparse.clone(), folders, WT, "left", "fail", false, 0, &folder_drop, "", None, None, "fail"),
        ("a folder only partly left out", sparse.clone(), BTreeSet::new(), LIST, "left", "fail", false, 2, &vec![], "", None, None, "fail"),
        ("claim", sparse.clone(), BTreeSet::new(), CLAIM, "left/out.rs", "pass", false, 2, &vec![], "", None, None, "pass"),
        ("group member", sparse, BTreeSet::new(), WT, "left/out.rs", "pass", true, 0, &dropped, "", None, None, "pass"),
        ("full checkout", BTreeSet::new(), BTreeSet::new(), WT, "left/out.rs", "fail", false, 2, &vec![], "", Some(Reason::Exit(1)), Some(Reason::Exit(1)), "fail"),
        ("skip beside pass", BTreeSet::new(), BTreeSet::new(), WT, "left/out.rs", "skipped", false, 2, &vec![], "", Some(Reason::Reported), None, "skipped"),
    ] {
        let launch = Launch { left_out, left_out_folders, ..Launch::default() };
        let db = Memory::default();
        let mut report = Report::default();
        let mut omitted = Vec::new();
        let ended = Instant::now();
        let runs = [(&a, Row::new(kind, name, "-")), (&b, Row::new(WT, "kept.rs", "hash"))]
            .into_iter().map(|(case, row)| {
                let (rows, group) = if grouped && case == &a {
                    (vec![], Some(("build".into(), "hash".into(), vec![row])))
                } else { (vec![row], None) };
                Completed { case, why: &[], tests_left: vec![], run: TestRun {
                    started: UNIX_EPOCH, started_monotonic: ended, ended_at: UNIX_EPOCH, ended_monotonic: ended, evidence: Default::default(), build_records: Default::default(),
                    reason: if case == &a { reason.clone() } else { None }, input_gap: 0, outcome: if case == &a || outcome != "skipped" { outcome } else { "pass" }.into(), why: String::new(), output: if case == &a { output } else { "" }.into(),
                    duration_ms: Some(1), file_duration_ms: None, rows, group,
                    untracked: Vec::new(), fault: None,
                } }
            }).collect();
        record(&launch, &db, &db, "host", &mut report, runs, &mut omitted, (&Latch::default(), &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed)),&|_| (".".to_string(), None));
        let observations = db.observations_of(&ids).unwrap();
        assert_eq!(observations.len(), saved, "{label}");
        if saved == 2 {
            let Some((_, history)) = observations.iter().find(|((test, _), _)| test == &a.id) else { panic!("{label}: no record of {}", a.id) };
            let Some(cjin_store::Recorded::Read(newest)) = history.last() else { panic!("{label}: newest record not readable: {history:?}") };
            assert_eq!(newest.reason, shown, "{label}: stored reason");
        }
        if let Some(ran) = report.ran.iter().find(|ran| ran.case == a) {
            assert_eq!(ran.reason, shown, "{label}: reported reason");
            assert_eq!(ran.outcome, reported_outcome, "{label}: reported outcome");
        }
        if outcome == "skipped" {
            assert_eq!(db.observations_of(&ids[..1]).unwrap().len(), 1);
            assert_eq!(db.observations_of(&ids[1..]).unwrap().len(), 1);
            assert_eq!(report.ran.len(), 2);
            let skip = &report.ran[0];
            let pass = &report.ran[1];
            assert_eq!((&skip.case, skip.outcome.as_str()), (&a, "skipped"));
            assert!(!skip.result_id.is_empty());
            assert_eq!((&pass.case, pass.outcome.as_str()), (&b, "pass"));
            assert!(!pass.result_id.is_empty());
        } else {
            assert_eq!(report.ran.len(), saved, "{label}");
        }
        assert!(report.pending.is_empty(), "{label}");
        assert!(report.findings.is_empty(), "{label}");
        assert_eq!(&omitted.iter().map(|(case, path, _)| (case.clone(), path.clone())).collect::<Vec<_>>(), expected, "{label}");
        assert!(omitted.iter().all(|(_, _, at)| *at == ended), "{label}");
        if let [first, second] = omitted.as_slice() {
            assert_eq!(first.2, second.2, "{label}");
        }
    }
}

#[test]
fn record_uses_earliest_matching_end_for_the_whole_batch() {
    let cases = ["A", "B", "C"].map(|name| TestCase {
        id: format!("p:pair.py::{name}"), runner: "p".into(),
        kind: TestKind::Pytest { node: format!("pair.py::{name}") },
    });
    let base = Instant::now() - std::time::Duration::from_secs(10);
    for (label, ends, grouped, expected_path) in [
        ("out of order", [1, 4, 2], false, "left/b.rs"),
        ("group member", [1, 4, 2], true, "left/b.rs"),
    ] {
        let launch = Launch { left_out: BTreeSet::from(["left/a.rs".into(), "left/b.rs".into()]), ..Launch::default() };
        let db = Memory::default();
        let mut report = Report::default();
        let mut omitted = Vec::new();
        let runs = cases.iter().zip(["kept.rs", "left/a.rs", "left/b.rs"]).zip(ends).enumerate()
            .map(|(index, ((case, path), seconds))| {
                let row = Row::new(WT, path, "hash");
                let (rows, group) = if grouped && index == 2 {
                    (vec![], Some(("build".into(), "hash".into(), vec![row])))
                } else { (vec![row], None) };
                Completed { case, why: &[], tests_left: vec![], run: TestRun {
                    started: UNIX_EPOCH, started_monotonic: base, ended_at: UNIX_EPOCH,
                    ended_monotonic: base + std::time::Duration::from_secs(seconds),
                    evidence: Default::default(), build_records: Default::default(), reason: None,
                    input_gap: 0, outcome: "pass".into(), why: String::new(), output: String::new(),
                    duration_ms: Some(1), file_duration_ms: None, rows, group, untracked: vec![], fault: None,
                } }
            }).collect();
        record(&launch, &db, &db, "host", &mut report, runs, &mut omitted,
            (&Latch::default(), &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed)), &|_| (".".into(), None));
        assert_eq!(omitted.iter().map(|(case, path, at)| (case.clone(), path.as_str(), *at)).collect::<Vec<_>>(),
            vec![(cases[0].clone(), "left/b.rs", base + std::time::Duration::from_secs(2)),
                 (cases[1].clone(), "left/a.rs", base + std::time::Duration::from_secs(2)),
                 (cases[2].clone(), expected_path, base + std::time::Duration::from_secs(2))], "{label}");
        assert!(report.ran.is_empty(), "{label}");
    }
}

#[test]
fn record_stores_a_skip_as_the_newest_record_over_a_pass_on_the_same_code() {
    let case = TestCase {
        id: "p:pair.py::A".into(), runner: "p".into(),
        kind: TestKind::Pytest { node: "pair.py::A".into() },
    };
    let db = Memory::default();
    let launch = Launch::default();
    let mut report = Report::default();
    let mut omitted = Vec::new();
    for outcome in ["pass", "skipped"] {
        let run = TestRun {
            started: UNIX_EPOCH, started_monotonic: Instant::now(), ended_at: UNIX_EPOCH, ended_monotonic: Instant::now(), evidence: Default::default(), build_records: Default::default(),
            reason: None, input_gap: 0, outcome: outcome.into(), why: String::new(), output: String::new(),
            duration_ms: Some(1), file_duration_ms: None, rows: vec![Row::new(WT, "pair.py", "hash")],
            group: None, untracked: Vec::new(), fault: None,
        };
        record(&launch, &db, &db, "host", &mut report, vec![Completed { case: &case, why: &[], tests_left: vec![], run }],
            &mut omitted,(&Latch::default(), &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed)), &|_| (".".to_string(), None));
    }
    let observations = db.observations_of(std::slice::from_ref(&case.id)).unwrap();
    assert_eq!(observations.len(), 1);
    let ((test, _), history) = observations.iter().next().unwrap();
    assert_eq!(test, &case.id);
    assert_eq!(history.len(), 2);
    let Some(cjin_store::Recorded::Read(newest)) = history.last() else { panic!("newest record not readable") };
    assert_eq!(newest.outcome, "skipped");
    assert_eq!(report.ran.len(), 2);
    assert!(!report.ran[0].result_id.is_empty());
    assert!(!report.ran[1].result_id.is_empty());
    assert_ne!(report.ran[0].result_id, report.ran[1].result_id);
}

#[test]
fn record_reports_skip_text_only_under_the_cases_runner_kind() {
    let case = TestCase {
        id: "p:pair.py::A".into(), runner: "p".into(),
        kind: TestKind::Pytest { node: "pair.py::A".into() },
    };
    for (kind, outcome, reason) in [
        ("cargo", "error", Some(Reason::Exit(1))),
        ("swift", "skipped", None),
    ] {
        let kinds = [("p".to_string(), kind.to_string())].into_iter().collect();
        let launch = Launch { kinds, ..Launch::default() };
        let db = Memory::default();
        let mut report = Report::default();
        let mut omitted = Vec::new();
        let runs = vec![Completed { case: &case, why: &[], tests_left: vec![], run: TestRun {
            started: UNIX_EPOCH, started_monotonic: Instant::now(), ended_at: UNIX_EPOCH, ended_monotonic: Instant::now(), evidence: Default::default(), build_records: Default::default(),
            reason: Some(Reason::Exit(1)), input_gap: 0, outcome: "error".into(), why: String::new(),
            output: "the test was skipped when run, so it proves nothing".into(),
            duration_ms: Some(1), file_duration_ms: None, rows: vec![], group: None, untracked: Vec::new(), fault: None,
        } }];
        record(&launch, &db, &db, "host", &mut report, runs, &mut omitted, (&Latch::default(), &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed)),&|_| (".".to_string(), None));
        assert_eq!(report.ran.len(), 1, "{kind}: count");
        assert_eq!(report.ran[0].case, case, "{kind}: case");
        assert_eq!(report.ran[0].outcome, outcome, "{kind}: outcome");
        assert_eq!(report.ran[0].reason, reason, "{kind}: reason");
    }
}

#[test]
fn record_leaves_out_a_skip_that_read_a_left_out_path() {
    let case = TestCase {
        id: "p:pair.py::A".into(), runner: "p".into(),
        kind: TestKind::Pytest { node: "pair.py::A".into() },
    };
    let db = Memory::default();
    let launch = Launch::default();
    let mut report = Report::default();
    let mut omitted = Vec::new();
    let run = TestRun {
        started: UNIX_EPOCH, started_monotonic: Instant::now(), ended_at: UNIX_EPOCH, ended_monotonic: Instant::now(), evidence: Default::default(), build_records: Default::default(),
        reason: None, input_gap: 0, outcome: "pass".into(), why: String::new(), output: String::new(),
        duration_ms: Some(1), file_duration_ms: None, rows: vec![Row::new(WT, "left/out.rs", "hash")],
        group: None, untracked: Vec::new(), fault: None,
    };
    record(&launch, &db, &db, "host", &mut report, vec![Completed { case: &case, why: &[], tests_left: vec![], run }],
        &mut omitted, (&Latch::default(), &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed)), &|_| (".".to_string(), None));

    let launch = Launch { left_out: BTreeSet::from(["left/out.rs".to_string()]), ..Launch::default() };
    let mut report = Report::default();
    let mut omitted = Vec::new();
    let run = TestRun {
        started: UNIX_EPOCH, started_monotonic: Instant::now(), ended_at: UNIX_EPOCH, ended_monotonic: Instant::now(), evidence: Default::default(), build_records: Default::default(),
        reason: Some(Reason::Reported), input_gap: 0, outcome: "skipped".into(), why: String::new(), output: String::new(),
        duration_ms: Some(1), file_duration_ms: None, rows: vec![Row::new(WT, "left/out.rs", "hash")],
        group: None, untracked: Vec::new(), fault: None,
    };
    record(&launch, &db, &db, "host", &mut report, vec![Completed { case: &case, why: &[], tests_left: vec![], run }],
        &mut omitted, (&Latch::default(), &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed)), &|_| (".".to_string(), None));

    assert_eq!(omitted.iter().map(|(case, path, _)| (case.clone(), path.clone())).collect::<Vec<_>>(),
        vec![(case.clone(), "left/out.rs".to_string())]);
    assert!(report.ran.is_empty());
    assert!(report.pending.is_empty());
    assert!(report.findings.is_empty());
    let observations = db.observations_of(std::slice::from_ref(&case.id)).unwrap();
    assert_eq!(observations.len(), 1);
    let ((test, _), history) = observations.iter().next().unwrap();
    assert_eq!(test, &case.id);
    assert_eq!(history.len(), 1);
    let Some(cjin_store::Recorded::Read(newest)) = history.last() else { panic!("newest record not readable") };
    assert_eq!(newest.outcome, "pass");
}

#[test]
fn launch_keeps_one_staged_run_per_recorded_run_and_none_for_a_dropped_one() {
    let case = TestCase {
        id: "p:pair.py::A".into(), runner: "p".into(),
        kind: TestKind::Pytest { node: "pair.py::A".into() },
    };
    let db = Memory::default();
    db.start_call(&cjin_store::CallStart {
        pid: 123, started_ms: 1000, folder: "/repo".into(), commit: None, kind: cjin_store::CallKind::Prove,
    }).unwrap();
    let mut launch = Launch {
        watch: cjin_rows::WatchMode::Files,
        files: [(case.id.clone(), case.file())].into_iter().collect(),
        ..Launch::default()
    };
    let mut report = Report::default();
    let cases = [(case.clone(), vec!["new test".to_string()])];
    for left_out in [BTreeSet::new(), BTreeSet::new(), BTreeSet::from(["left/out.rs".to_string()])] {
        launch.left_out = left_out;
        launch.run(&db, &db, "host", &cases, &mut report, 1,
            &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
            |_| (".".to_string(), None),
            |_| Ok(vec![TestRun {
                started: UNIX_EPOCH, started_monotonic: Instant::now(), ended_at: UNIX_EPOCH, ended_monotonic: Instant::now(), evidence: Default::default(), build_records: Default::default(),
                reason: None, input_gap: 0, outcome: "pass".into(), why: String::new(), output: String::new(),
                duration_ms: Some(1), file_duration_ms: None, rows: vec![Row::new(WT, "left/out.rs", "hash")],
                group: None, untracked: Vec::new(), fault: None,
            }])).unwrap();
    }
    assert_eq!(launch.read_left_out.iter().map(|(case, path, _)| (case.clone(), path.clone())).collect::<Vec<_>>(),
        [(case.clone(), "left/out.rs".to_string())]);
    let reported: Vec<_> = report.ran.iter().map(|ran| vec![ran.result_id.clone()]).collect();
    let staged: Vec<_> = launch.staged_runs.iter().map(|staged| staged.result_ids.clone()).collect();
    assert_eq!(staged.len(), 2);
    assert_eq!(staged, reported);
    assert_ne!(staged[0], staged[1]);
    assert_ne!(launch.staged_runs[0].id, launch.staged_runs[1].id);
    let linked: Vec<_> = report.ran.iter().map(|ran| ran.staged_run.as_deref()).collect();
    assert_eq!(linked, [Some(launch.staged_runs[0].id.as_str()), Some(launch.staged_runs[1].id.as_str())]);
}
