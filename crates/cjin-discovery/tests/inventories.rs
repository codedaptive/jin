// codechi:test rit
use cjin_cases::RunnerConfig;
use cjin_discovery::{discover_all, matching_inventory};
use cjin_rows::{Row, WT};
use cjin_store::{Deadline, Inventories, Unusable};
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
    db.save_inventory_needing("r:a", "match", &[Row::new(WT, "a", "new")], &["r:a/unit/lib::one".into()], &[], Some(&Default::default())).unwrap();
    let (tests, listed, _, _) = discover_all(&configs, &Default::default(), &|_| &runner, &|roots, _| assert_eq!(roots, ["b"]), &|_| "new".into(), &|_| "new".into(), &db, std::time::Duration::from_secs(360)).unwrap();
    assert_eq!(tests[0].id, "r:a/unit/lib::one");
    assert_eq!(listed, ["r:b"]);
    let (_, listed, _, _) =
        discover_all(&configs, &Default::default(), &|_| panic!("cached test listed"), &|roots, _| assert!(roots.is_empty()), &|_| "new".into(), &|_| "new".into(), &db, std::time::Duration::from_secs(360)).unwrap();
    assert!(listed.is_empty());
}

#[test]
fn unusable_store_lists_fresh() {
    let db = Memory::default().with_deadline(Deadline::new(std::time::Duration::ZERO));
    let configs = [RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None }];
    let runner = Fake {
        rows: vec![Row::new(WT, "a", "new")],
        results: ["r:a/unit/lib::one", "r:a/unit/lib::two"].into_iter()
            .map(|id| (id.into(), Err(cjin_runner::RunError::unknown(id)))).collect(),
        ..Fake::default()
    };
    let (tests, listed, _, refused) =
        discover_all(&configs, &Default::default(), &|_| &runner, &|roots, _| assert_eq!(roots, ["a"]), &|_| "new".into(), &|_| "new".into(), &db, std::time::Duration::from_secs(360)).unwrap();
    assert_eq!(tests.iter().map(|test| test.id.as_str()).collect::<Vec<_>>(), ["r:a/unit/lib::one", "r:a/unit/lib::two"]);
    assert_eq!(listed, ["r:a"]);
    assert!(Unusable::of(refused.store.as_deref().unwrap()).is_some());
}

#[test]
fn ignored_ids_survive_cached_discovery() {
    let db = Memory::default();
    let configs = [RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into(), "b".into()], program: None }];
    let row = Row::new(WT, "file", "hash");
    db.save_inventory_needing("r:a", "k", &[row.clone()], &[], &["r:a/unit/lib::skip".into()], Some(&Default::default())).unwrap();
    let runner = Fake { rows: vec![row], ignored: vec!["r:b/unit/lib::other".into()], ..Default::default() };
    for expected in [vec!["r:b"], vec![]] {
        let (tests, listed, ignored, _) = discover_all(&configs, &Default::default(), &|_| &runner, &|_, _| {}, &|r| r.hash.clone(), &|r| r.hash.clone(), &db, std::time::Duration::from_secs(360)).unwrap();
        assert!(tests.is_empty());
        assert_eq!(listed, expected);
        assert_eq!(ignored, ["r:a/unit/lib::skip", "r:b/unit/lib::other"]);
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
    for (name, listed, fatal) in [
        ("build stop", "1:build failed: missing feature",
         "1:r:t tests p/a.py, which no longer exists. Delete the test or point it at the new file.\nbuild failed: missing feature"),
        ("not a build failure", "build failed: missing feature",
         "4:build failed: missing feature\ntool fault: internal; slower path: the tests run by their own tool, without Jin"),
    ] {
        let runner = Fake { listing_error: Some(cjin_runner::ListingError::Fatal(listed.into())), ..Default::default() };
        let (_, _, _, refused) = discover_all(&configs, &Default::default(), &|_| &runner, &|_, _| {}, &|_| "-".into(), &|_| "-".into(), &db, std::time::Duration::from_secs(360)).unwrap();
        assert_eq!(refused.fatal.as_deref(), Some(fatal), "{name}");
        assert_eq!(refused.failed, ["r:p"], "{name}");
        assert_eq!(refused.messages, [format!("r:p: {listed}")], "{name}");
    }
    for (name, listed, fatal, message) in [
        ("untagged refusal", "3:listing unavailable",
         "4:listing unavailable\ntool fault: internal; slower path: the tests run by their own tool, without Jin", "r:p: listing unavailable"),
        ("named fault", "3:cargo is not installed\ntool fault: tool-missing; slower path: cargo installed, then the same command",
         "4:cargo is not installed\ntool fault: tool-missing; slower path: cargo installed, then the same command",
         "r:p: cargo is not installed\ntool fault: tool-missing; slower path: cargo installed, then the same command"),
        ("build stop", "1:build failed: error[E0425]", "1:build failed: error[E0425]", "r:p: 1:build failed: error[E0425]"),
    ] {
        let db = Memory::default();
        let runner = Fake { listing_error: Some(cjin_runner::ListingError::Fatal(listed.into())), ..Default::default() };
        let (_, _, _, refused) = discover_all(&configs, &Default::default(), &|_| &runner, &|_, _| {}, &|_| "present".into(), &|_| "present".into(), &db, std::time::Duration::from_secs(360)).unwrap();
        assert_eq!(refused.fatal.as_deref(), Some(fatal), "{name}");
        assert_eq!(refused.messages, [message], "{name}");
    }
}

#[test]
fn a_told_stop_during_a_listing_ends_the_call_as_the_stop() {
    let db = Memory::default();
    let configs = [
        RunnerConfig { name: "s".into(), kind: "swift".into(), roots: vec!["a".into()], program: None },
        RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["b".into()], program: None },
    ];
    db.save_inventory("s:a", "old", &[Row::new(WT, "a", "old")], &["s:a/stale".into()], &[]).unwrap();
    let stopped = Fake {
        listing_error: Some(cjin_runner::ListingError::Pending {
            message: cjin_runner::told_to_stop("swift package describe"),
            tracer_fault: false,
            tests: vec![],
        }),
        ..Default::default()
    };
    let runner = Fake { rows: vec![Row::new(WT, "b", "1")], ..Default::default() };
    let (_, _, _, refused) = discover_all(
        &configs, &Default::default(), &|kind| if kind == "swift" { &stopped } else { &runner }, &|_, _| {}, &|_| "1".into(), &|_| "1".into(), &db, std::time::Duration::from_secs(360),
    ).unwrap();
    assert_eq!(refused.stopped, Some(("s:a".to_string(), "swift package describe was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.".to_string())));
    assert_eq!(refused.failed, ["s:a"]);
    assert_eq!(refused.messages, ["s:a: swift package describe was stopped, with every process it started, because Jin was told to stop; it runs again on the next call."]);
    assert!(refused.faulted.is_empty());
    assert!(refused.fatal.is_none());
    assert!(refused.pending.is_empty());
    assert!(db.inventories_of("r:b").unwrap().is_empty());
    assert_eq!(db.inventories_of("s:a").unwrap().iter().map(|inventory| inventory.key.as_str()).collect::<Vec<_>>(), ["old"]);
}

#[test]
fn a_fault_leaves_prior_names_pending_and_does_not_block_another_source() {
    let db = Memory::default();
    let config = RunnerConfig { name: "r".into(), kind: "pytest".into(), roots: vec!["a".into(), "b".into()], program: None };
    db.save_inventory("r:a", "old", &[Row::new(WT, "a", "old")], &["r:stale".into()], &[]).unwrap();
    db.save_inventory_needing("r:b", "match", &[Row::new(WT, "b", "now")], &["r:current".into()], &[], Some(&Default::default())).unwrap();
    let error = cjin_runner::ListingError::Pending { message: "trace lost".into(), tracer_fault: true, tests: vec![] };
    let runner = Fake { listing_error: Some(error), ..Default::default() };
    let (tests, listed, _, refused) = discover_all(&[config], &Default::default(), &|_| &runner, &|_, _| {}, &|_| "now".into(), &|_| "now".into(), &db, std::time::Duration::from_secs(360)).unwrap();
    assert!(listed.is_empty());
    assert_eq!(tests.len(), 1);
    assert_eq!(tests[0].id, "r:current");
    assert_eq!(refused.pending[0].0.id, "r:stale");
    assert_eq!(refused.pending[0].1, ["r:a: trace lost"]);
    assert_eq!(db.inventories_of("r:a").unwrap()[0].key, "old");
}
