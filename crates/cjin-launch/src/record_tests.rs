// codechi:test zut
use super::*;
use cjin_cases::TestKind;
use cjin_rows::{Row, CLAIM, LIST, STAT, WT};
use store_memory::Memory;

fn passed(case: &TestCase) -> TestRun {
    TestRun {
        reason: None, input_gap: 0, outcome: "pass".into(), why: String::new(), output: case.id.clone(),
        leftovers: vec![], duration_ms: 1, rows: vec![], group: None,
    }
}

#[test]
fn launch_saves_versions_learned_by_each_runner() {
    let cases = ["r", "py"].map(|runner| (TestCase {
        id: format!("{runner}:pair.py::A"), runner: runner.into(), kind: TestKind::Pytest { node: "pair.py::A".into() },
    }, vec![]));
    let db = Memory::default();
    let mut report = Report::default();
    let learned = std::sync::Mutex::new(Vec::new());
    Launch::default().run(&db, "host", &cases, &mut report, 1, |_| true, |runner| {
        assert!(learned.lock().unwrap().iter().any(|name| name == runner));
        (runner == "r").then(|| vec![("rustc".into(), "1.80".into()), ("cargo".into(), "1.80".into())])
    }, |unit| {
        learned.lock().unwrap().push(unit[0].runner.clone());
        Ok(vec![passed(unit[0])])
    }).unwrap();
    let ids: Vec<_> = report.ran.iter().map(|run| run.result_id.as_str()).collect();
    assert_eq!(ids.len(), 2);
    assert_eq!(ids.iter().copied().collect::<BTreeSet<_>>().len(), ids.len());
    for (id, output) in ids.iter().zip(["r:pair.py::A", "py:pair.py::A"]) {
        assert!(!id.is_empty());
        assert_eq!(db.output_for(id).unwrap().as_deref(), Some(output));
    }
    for (version, rust, python) in [
        ("1.80", Some("r:pair.py::A"), Some("py:pair.py::A")),
        ("1.81", None, Some("py:pair.py::A")),
    ] {
        db.prune(&Prune { live: Some(Live { folders: vec![], commits: vec![] }), versions: vec![
            ("r".into(), vec![("rustc".into(), "1.80".into()), ("cargo".into(), version.into())]),
            ("py".into(), vec![("pytest".into(), "8".into())]),
        ] }).unwrap();
        assert_eq!(db.output_for(ids[0]).unwrap().as_deref(), rust, "{version}");
        assert_eq!(db.output_for(ids[1]).unwrap().as_deref(), python, "{version}");
    }
}

#[test]
fn record_restores_interleaved_runner_ids() {
    let cases = [("r", "A"), ("py", "B"), ("r", "C")].map(|(runner, name)| TestCase {
        id: format!("{runner}:pair.py::{name}"), runner: runner.into(), kind: TestKind::Pytest { node: format!("pair.py::{name}") },
    });
    let runs = cases.iter().map(|case| Completed { case, why: &[], run: passed(case) }).collect();
    let mut report = Report::default();
    let db = Memory::default();
    record(&Launch::default(), &db, "host", &mut report, runs, &mut vec![], &OnceLock::new(), &|_| None);
    let ids: Vec<_> = report.ran.iter().map(|run| run.result_id.as_str()).collect();
    assert_eq!(ids.len(), 3);
    assert_eq!(ids.iter().copied().collect::<BTreeSet<_>>().len(), ids.len());
    for (id, output) in ids.iter().zip(["r:pair.py::A", "py:pair.py::B", "r:pair.py::C"]) {
        assert!(!id.is_empty());
        assert_eq!(db.output_for(id).unwrap().as_deref(), Some(output));
    }
}

#[test]
fn record_keeps_ids_when_the_next_runner_cannot_save() {
    let cases = [("r", "A"), ("py", "B"), ("r", "C")].map(|(runner, name)| TestCase {
        id: format!("{runner}:pair.py::{name}"), runner: runner.into(), kind: TestKind::Pytest { node: format!("pair.py::{name}") },
    });
    let db = Memory::default();
    let bounded = db.clone().with_deadline(Deadline::new(Duration::ZERO));
    let mut report = Report::default();
    let unusable = OnceLock::new();
    let runs = cases.iter().map(|case| Completed { case, why: &[], run: passed(case) }).collect();
    record(&Launch::default(), &bounded, "host", &mut report, runs, &mut vec![], &unusable, &|_| None);
    assert!(unusable.get().is_some());
    assert_eq!(report.ran.len(), 3);
    for (index, output) in [(0, Some("r:pair.py::A")), (1, None), (2, Some("r:pair.py::C"))] {
        let id = &report.ran[index].result_id;
        assert_eq!(id.is_empty(), output.is_none(), "{index}");
        assert_eq!(db.output_for(id).unwrap().as_deref(), output, "{index}");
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
                } }
            }).collect();
        record(&launch, &db, "host", &mut report, runs, &mut omitted, &OnceLock::new(), &|_| None);
        assert_eq!(db.observations_of(&ids).unwrap().len(), saved, "{label}");
        assert_eq!(report.ran.len(), saved, "{label}");
        assert!(report.pending.is_empty(), "{label}");
        assert!(report.findings.is_empty(), "{label}");
        assert_eq!(&omitted, expected, "{label}");
    }
}
