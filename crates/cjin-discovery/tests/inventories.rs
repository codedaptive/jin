use cjin_cases::RunnerConfig;
use cjin_discovery::{discover_all, matching_inventory};
use cjin_rows::{Row, WT};
use cjin_store::Inventories;
use runner_fake::Fake;
use store_memory::Memory;

#[test]
fn empty_and_stale_inventories_cannot_answer() {
    let db = Memory::default();
    db.save_inventory("r:p", "empty", &[], &["r:bad".into()], &[]).unwrap();
    db.save_inventory("r:p", "old", &[Row::new(WT, "p", "1")], &[], &[]).unwrap();
    assert!(matching_inventory(&db, "r:p", &|_| "2".into()).unwrap().is_none());
    assert_eq!(matching_inventory(&db, "r:p", &|_| "1".into()).unwrap().unwrap().key, "old");
}
#[test]
fn relists_only_changed_roots() {
    let db = Memory::default();
    let configs = [RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into(), "b".into()], program: None }];
    let runner = Fake { rows: vec![Row::new(WT, "b", "new")], ..Fake::default() };
    db.save_inventory("r:a", "match", &[Row::new(WT, "a", "new")], &["r:a/unit/lib::one".into()], &[]).unwrap();
    let (tests, listed, _) = discover_all(&configs, &|_| &runner, &|roots| assert_eq!(roots, ["b"]), &|_| "new".into(), &db).unwrap();
    assert_eq!(tests[0].id, "r:a/unit/lib::one");
    assert_eq!(listed, ["r:b"]);
    let (_, listed, _) =
        discover_all(&configs, &|_| panic!("cached test listed"), &|roots| assert!(roots.is_empty()), &|_| "new".into(), &db).unwrap();
    assert!(listed.is_empty());
}

#[test]
fn one_ignored_finding_survives_cached_discovery() {
    let db = Memory::default();
    let configs = [RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into(), "b".into()], program: None }];
    let row = Row::new(WT, "file", "hash");
    db.save_inventory("r:a", "k", &[row.clone()], &[], &["r:a/unit/lib::skip".into()]).unwrap();
    let runner = Fake { rows: vec![row], ignored: vec!["r:b/unit/lib::other".into()], ..Default::default() };
    for expected in [vec!["r:b"], vec![]] {
        let (tests, listed, finding) = discover_all(&configs, &|_| &runner, &|_| {}, &|r| r.hash.clone(), &db).unwrap();
        assert!(tests.is_empty());
        assert_eq!(listed, expected);
        assert_eq!(finding.unwrap(), "2 tests are marked ignored and never run: r:a/unit/lib::skip, r:b/unit/lib::other");
    }
}

#[test]
fn failed_listing_keeps_its_error_after_the_test_of_a_deleted_file() {
    use cjin_store::{Observations, SavedRun};
    let db = Memory::default();
    let configs = [RunnerConfig { name: "r".into(), kind: "pytest".into(), roots: vec!["p".into()], program: None }];
    let rows = [Row::new(WT, "p/a.py", "old")];
    db.save_inventory("r:p", "k", &rows, &["r:t".into()], &[]).unwrap();
    db.save_run(&SavedRun {
        test: "r:t",
        key: "k",
        rows: &rows,
        duration_ms: 1,
        platform: "p",
        outcome: "pass",
        output: "",
        caller: "test",
        imports: &[],
        group: None,
    })
    .unwrap();
    let fault = Fake { listing_error: Some("4:trace lost".into()), ..Default::default() };
    let err = discover_all(&configs, &|_| &fault, &|_| {}, &|_| "-".into(), &db).unwrap_err();
    assert_eq!(err, "4:trace lost");
    let runner = Fake { listing_error: Some("build failed: missing feature".into()), ..Default::default() };
    let err = discover_all(&configs, &|_| &runner, &|_| {}, &|_| "-".into(), &db).unwrap_err();
    assert_eq!(err, "1:r:t tests p/a.py, which no longer exists. Delete the test or point it at the new file.\nbuild failed: missing feature");
}
