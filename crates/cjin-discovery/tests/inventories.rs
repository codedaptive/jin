// codechi:test rit
use cjin_cases::RunnerConfig;
use cjin_discovery::{discover_all, discover_listed, matching_inventory};
use cjin_rows::{Row, WT};
use cjin_store::Inventories;
use runner_fake::Fake;
use store_memory::Memory;

#[test]
fn empty_and_stale_inventories_cannot_answer() {
    let db = Memory::default();
    db.save_inventory("r:p", "empty", &[], &["r:bad".into()], &[]).unwrap();
    db.save_inventory("r:p", "old", &[Row::new(WT, "p", "1")], &[], &[]).unwrap();
    assert!(matching_inventory(&db, "r:p", &|_| "2".into(), &|_| true).unwrap().is_none());
    assert_eq!(matching_inventory(&db, "r:p", &|_| "1".into(), &|_| true).unwrap().unwrap().key, "old");
}
#[test]
fn relists_only_changed_roots() {
    let db = Memory::default();
    let configs = [RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into(), "b".into()], program: None }];
    let runner = Fake { rows: vec![Row::new(WT, "b", "new")], ..Fake::default() };
    db.save_inventory("r:a", "match", &[Row::new(WT, "a", "new")], &["r:a/unit/lib::one".into()], &[]).unwrap();
    let (tests, listed, _, _) = discover_all(&configs, &|_| &runner, &|roots| assert_eq!(roots, ["b"]), &|_| "new".into(), &db).unwrap();
    assert_eq!(tests[0].id, "r:a/unit/lib::one");
    assert_eq!(listed, ["r:b"]);
    let (_, listed, _, _) =
        discover_all(&configs, &|_| panic!("cached test listed"), &|roots| assert!(roots.is_empty()), &|_| "new".into(), &db).unwrap();
    assert!(listed.is_empty());
}

#[test]
fn one_ignored_finding_survives_cached_discovery() {
    let db = Memory::default();
    let configs = [RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into(), "b".into()], program: None }];
    let row = Row::new(WT, "file", "hash");
    db.save_inventory("r:a", "k", std::slice::from_ref(&row), &[], &["r:a/unit/lib::skip".into()]).unwrap();
    let runner = Fake { rows: vec![row], ignored: vec!["r:b/unit/lib::other".into()], ..Default::default() };
    for expected in [vec!["r:b"], vec![]] {
        let (tests, listed, finding, _) = discover_all(&configs, &|_| &runner, &|_| {}, &|r| r.hash.clone(), &db).unwrap();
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
        group: None,
    })
    .unwrap();
    let fault = Fake { listing_error: Some(cjin_runner::ListingError::Fatal("4:trace lost".into())), ..Default::default() };
    let err = discover_all(&configs, &|_| &fault, &|_| {}, &|_| "-".into(), &db).unwrap_err();
    assert_eq!(err, "4:trace lost");
    let runner = Fake { listing_error: Some(cjin_runner::ListingError::Fatal("build failed: missing feature".into())), ..Default::default() };
    let (_, _, _, refused) = discover_all(&configs, &|_| &runner, &|_| {}, &|_| "-".into(), &db).unwrap();
    assert_eq!(refused.fatal.as_deref(), Some("1:r:t tests p/a.py, which no longer exists. Delete the test or point it at the new file.\nbuild failed: missing feature"));
    assert_eq!(refused.failed, ["r:p"]);
    assert_eq!(refused.messages, ["r:p: build failed: missing feature"]);
}

#[test]
fn a_fault_leaves_prior_names_pending_and_does_not_block_another_source() {
    let db = Memory::default();
    let config = RunnerConfig { name: "r".into(), kind: "pytest".into(), roots: vec!["a".into(), "b".into()], program: None };
    db.save_inventory("r:a", "old", &[Row::new(WT, "a", "old")], &["r:stale".into()], &[]).unwrap();
    db.save_inventory("r:b", "match", &[Row::new(WT, "b", "now")], &["r:current".into()], &[]).unwrap();
    let error = cjin_runner::ListingError::Pending { message: "trace lost".into(), tracer_fault: true, tests: vec![] };
    let runner = Fake { listing_error: Some(error), ..Default::default() };
    let (tests, listed, _, refused) = discover_all(&[config], &|_| &runner, &|_| {}, &|_| "now".into(), &db).unwrap();
    assert!(listed.is_empty());
    assert!(refused.tracer_fault);
    assert_eq!(tests.len(), 1);
    assert_eq!(tests[0].id, "r:current");
    assert!(refused.pending.is_empty());
    assert_eq!(refused.failed, ["r:a"]);
    assert_eq!(refused.messages, ["r:a: trace lost"]);
    assert_eq!(db.inventories_of("r:a").unwrap()[0].key, "old");
}

#[test]
fn inventory_requires_matching_tracked_reads() {
    let db = Memory::default();
    let rows = [Row::new(WT, "p/input", "abc")];
    db.save_inventory("r:p", "saved", &rows, &[], &[]).unwrap();
    for (tracked, hash, expected) in [(false, "abc", None), (true, "def", None), (true, "abc", Some("saved"))] {
        let found = matching_inventory(&db, "r:p", &|_| hash.into(), &|_| tracked).unwrap();
        assert_eq!(found.as_ref().map(|inv| inv.key.as_str()), expected, "tracked={tracked}, hash={hash}");
    }
}

#[test]
fn an_untracked_read_is_named_once_and_the_listing_is_used_only_now() {
    let db = Memory::default();
    let configs = [RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["p".into()], program: None }];
    let id = "r:p/unit/lib::one";
    let runner = Fake {
        rows: vec![Row::new(WT, "p/local", "abc"); 2],
        results: [(id.into(), Err(cjin_runner::RunError::unknown(id)))].into(),
        ..Default::default()
    };
    let (tests, listed, _, refused) = discover_listed(
        &configs, &|_| &runner, &|_| {}, &|_| "abc".into(), &|name| name != "p/local", &db,
    ).unwrap();
    assert_eq!(tests.iter().map(|test| test.id.as_str()).collect::<Vec<_>>(), ["r:p/unit/lib::one"]);
    assert_eq!(listed, ["r:p"]);
    assert!(db.inventories_of("r:p").unwrap().is_empty());
    assert_eq!(refused.untracked.len(), 1);
    assert_eq!(refused.untracked[0].matches("p/local").count(), 1);
}

#[test]
fn only_a_listing_placed_in_a_file_is_kept() {
    let configs = [RunnerConfig { name: "r".into(), kind: "swift".into(), roots: vec!["p".into()], program: None }];
    for (id, kept) in [("r:p/Tests/::one", 0), ("r:p/Tests/One.swift::one", 1)] {
        let db = Memory::default();
        let runner = Fake {
            rows: vec![Row::new(WT, "p/Package.swift", "abc")],
            results: [(id.into(), Err(cjin_runner::RunError::unknown(id)))].into(),
            ..Default::default()
        };
        let (tests, listed, _, refused) = discover_listed(
            &configs, &|_| &runner, &|_| {}, &|_| "abc".into(), &|_| true, &db,
        ).unwrap();
        assert_eq!(tests.iter().map(|test| test.id.as_str()).collect::<Vec<_>>(), [id]);
        assert_eq!(listed, ["r:p"]);
        assert_eq!(db.inventories_of("r:p").unwrap().len(), kept, "{id}");
        assert!(refused.untracked.is_empty());
    }
}
