// codechi:test zut
use super::*;
use cjin_cases::TestKind;
use cjin_rows::{registration_key, Row, CLAIM, DECL, LIST, STAT, WT};
use store_memory::Memory;

#[test]
fn report_adds_a_fail_or_errors_why_to_the_rows_why() {
    let case = TestCase { id: "p:t".into(), runner: "p".into(), kind: TestKind::Pytest { node: "t".into() } };
    for (outcome, why, expected) in [
        ("fail", "x changed while p:t ran. Prove again when nothing is editing the tree.",
            vec!["changed: x", "x changed while p:t ran. Prove again when nothing is editing the tree."]),
        ("fail", "", vec!["changed: x"]),
        ("error", "boom", vec!["changed: x", "boom"]),
        ("error", "", vec!["changed: x"]),
    ] {
        let mut report = Report::default();
        Completed { case: &case, why: &["changed: x".into()], run: TestRun {
            reason: None, input_gap: 0, outcome: outcome.into(), why: why.into(), output: String::new(),
            leftovers: vec![], duration_ms: 1, rows: vec![], group: None, untracked: vec![],
        } }.report(&mut report, "result".into());
        assert_eq!(report.ran[0].why, expected, "{outcome}: {why}");
    }
}

#[test]
fn report_carries_the_runs_reason() {
    use cjin_rows::Reason;

    let case = TestCase { id: "p:t".into(), runner: "p".into(), kind: TestKind::Pytest { node: "t".into() } };
    for (label, outcome, reason, expected) in [
        ("exit", "error", Some(Reason::Exit(3)), Some(Reason::Exit(3))),
        ("signal", "error", Some(Reason::Signal("SIGKILL".into())), Some(Reason::Signal("SIGKILL".into()))),
        ("reported", "pass", Some(Reason::Reported), Some(Reason::Reported)),
        ("unknown", "pass", None, None),
    ] {
        let mut report = Report::default();
        Completed { case: &case, why: &[], run: TestRun {
            reason, input_gap: 0, outcome: outcome.into(), why: String::new(), output: String::new(),
            leftovers: vec![], duration_ms: 1, rows: vec![], group: None, untracked: vec![],
        } }.report(&mut report, "result".into());
        assert_eq!(report.ran[0].reason, expected, "{label}");
    }
}

#[test]
fn record_drops_the_whole_file_run_only_for_left_out_reads() {
    let [a, b] = ["A", "B"].map(|name| TestCase {
        id: format!("p:pair.py::{name}"), runner: "p".into(),
        kind: TestKind::Pytest { node: format!("pair.py::{name}") },
    });
    let ids = [a.id.clone(), b.id.clone()];
    let dropped = vec![(a.clone(), "left/out.rs".into()), (b.clone(), "left/out.rs".into())];
    let folder_drop = vec![(a.clone(), "left".into()), (b.clone(), "left".into())];
    let sparse = BTreeSet::from(["left/out.rs".to_string()]);
    let folders = BTreeSet::from(["left".to_string()]);
    for (label, left_out, left_out_folders, kind, name, outcome, grouped, saved, expected) in [
        ("worktree", sparse.clone(), BTreeSet::new(), WT, "left/out.rs", "pass", false, 0, &dropped),
        ("failed open", sparse.clone(), BTreeSet::new(), WT, "left/out.rs", "fail", false, 0, &dropped),
        ("stat", sparse.clone(), BTreeSet::new(), STAT, "left/out.rs", "pass", false, 0, &dropped),
        ("listing", sparse.clone(), BTreeSet::new(), LIST, "left/out.rs", "fail", false, 0, &dropped),
        ("listing a left-out folder", sparse.clone(), folders.clone(), LIST, "left", "fail", false, 0, &folder_drop),
        ("stat of a left-out folder", sparse.clone(), folders.clone(), STAT, "left", "pass", false, 0, &folder_drop),
        ("untyped read of a left-out folder", sparse.clone(), folders, WT, "left", "fail", false, 0, &folder_drop),
        ("a folder only partly left out", sparse.clone(), BTreeSet::new(), LIST, "left", "fail", false, 2, &vec![]),
        ("claim", sparse.clone(), BTreeSet::new(), CLAIM, "left/out.rs", "pass", false, 2, &vec![]),
        ("group member", sparse, BTreeSet::new(), WT, "left/out.rs", "pass", true, 0, &dropped),
        ("full checkout", BTreeSet::new(), BTreeSet::new(), WT, "left/out.rs", "fail", false, 2, &vec![]),
    ] {
        let launch = Launch { left_out, left_out_folders, ..Launch::default() };
        let db = Memory::default();
        let mut report = Report::default();
        let mut omitted = Vec::new();
        let runs = [(&a, Row::new(kind, name, "-")), (&b, Row::new(WT, "kept.rs", "hash"))]
            .into_iter().map(|(case, row)| {
                let (rows, group) = if grouped && case == &a {
                    (vec![], Some(("build".into(), "hash".into(), vec![row])))
                } else { (vec![row], None) };
                Completed { case, why: &[], run: TestRun {
                    reason: None, input_gap: 0, outcome: outcome.into(), why: String::new(), output: String::new(),
                    leftovers: vec![], duration_ms: 1, rows, group,
                    untracked: Vec::new(),
                } }
            }).collect();
        record(&launch, &db, "host", &mut report, runs, &mut omitted, &OnceLock::new());
        assert_eq!(db.observations_of(&ids).unwrap().len(), saved, "{label}");
        assert_eq!(report.ran.len(), saved, "{label}");
        assert!(report.pending.is_empty(), "{label}");
        assert!(report.findings.is_empty(), "{label}");
        assert_eq!(&omitted, expected, "{label}");
    }
}

#[test]
fn record_stores_a_skip_current_while_its_reads_hold() {
    let pytest = |name: &str| TestCase { id: format!("p:s.py::{name}"), runner: "p".into(), kind: TestKind::Pytest { node: format!("s.py::{name}") } };
    let cargo = |name: &str| TestCase {
        id: format!("c:pkg/test/t::{name}"), runner: "c".into(),
        kind: TestKind::Cargo { root: "pkg".into(), kind: "test".into(), target: "t".into(), name: name.into() },
    };
    for (runner, make, file, prefix) in [("pytest", &pytest as &dyn Fn(&str) -> TestCase, "s.py", ""), ("cargo", &cargo, "pkg/tests/t.rs", "cargo-v3:")] {
        let [skip, pass] = ["skip", "pass"].map(make);
        let db = Memory::default();
        let launch = Launch::default();
        let mut keys = Vec::new();
        for (step, hash) in [("first", "h1"), ("unchanged reads", "h1"), ("changed read", "h2")] {
            let label = format!("{runner}, {step}");
            let mut report = Report::default();
            let runs = [(&skip, "skipped", "SKIPPED [1] s.py:3: no network"), (&pass, "pass", "")].map(|(case, outcome, output)| {
                Completed { case, why: &[], run: TestRun {
                    reason: None, input_gap: 0, outcome: outcome.into(), why: String::new(), output: output.into(),
                    leftovers: vec![], duration_ms: 7, rows: vec![Row::new(WT, "x.py", hash)], group: None, untracked: vec![],
                } }
            });
            record(&launch, &db, "host", &mut report, runs.into(), &mut Vec::new(), &OnceLock::new());
            let index = db.registrations_of(&[skip.id.clone(), pass.id.clone()]).unwrap().latest_key;
            let expected_rows = [Row::new(WT, "x.py", hash), Row::new(DECL, format!("isolation:{file}"), "file")];
            let expected_key = format!("{prefix}{}", registration_key(&expected_rows));
            for (case, outcome) in [(&skip, "skipped"), (&pass, "pass")] {
                let key = index.get(&case.id).and_then(|newest| newest.usable()).unwrap_or_else(|| panic!("{label}: {outcome} is not stored"));
                assert_eq!(key, expected_key, "{label}: {outcome}");
                let ran = report.ran.iter().find(|ran| &ran.case == case).expect(&label);
                assert_eq!(ran.outcome, outcome, "{label}");
                let stored = &db.observations_of(std::slice::from_ref(&case.id)).unwrap()[&(case.id.clone(), key.to_string())];
                assert!(!stored.is_empty() && stored.iter().all(|o| o.outcome == outcome), "{label}: {outcome}");
                if outcome == "skipped" {
                    assert_eq!(ran.result_id, "", "{label}: a skip's id is never a result id");
                } else {
                    assert!(stored.iter().any(|o| o.id == ran.result_id), "{label}: {outcome}");
                }
            }
            let key = expected_key;
            let skip_ids: Vec<_> = db.observations_of(std::slice::from_ref(&skip.id)).unwrap()[&(skip.id.clone(), key.clone())]
                .iter().map(|o| o.id.clone()).collect();
            assert!(skip_ids.iter().all(|id| db.output_for(id).unwrap().as_deref() == Some("")), "{label}");
            let mut rows: Vec<_> = db.rows_of(&skip.id, &key).unwrap().into_iter().map(|r| (r.kind, r.name, r.hash)).collect();
            rows.sort();
            let mut want: Vec<_> = expected_rows.into_iter().map(|r| (r.kind, r.name, r.hash)).collect();
            want.sort();
            assert_eq!(rows, want, "{label}");
            assert!(db.readers(WT, "x.py").unwrap().contains(&(skip.id.clone(), key.clone())), "{label}");
            keys.push(key);
        }
        assert_eq!(keys[0], keys[1], "{runner}: unchanged reads keep the stored skip's key");
        assert_ne!(keys[1], keys[2], "{runner}: a changed read is a new key");
    }
}
