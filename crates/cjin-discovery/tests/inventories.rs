// codechi:test rit
use cjin_cases::RunnerConfig;
use cjin_discovery::{discover_all, discover_listed, matching_inventory};
use cjin_rows::{Row, LIST, WT};
use cjin_runner::ListingError;
use cjin_store::{Deadline, Inventories, Unusable};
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
        discover_all(&configs, &|_| &runner, &|roots| assert_eq!(roots, ["a"]), &|_| "new".into(), &db).unwrap();
    assert_eq!(tests.iter().map(|test| test.id.as_str()).collect::<Vec<_>>(), ["r:a/unit/lib::one", "r:a/unit/lib::two"]);
    assert_eq!(listed, ["r:a"]);
    assert!(Unusable::of(refused.store.as_deref().unwrap()).is_some());
}

#[test]
fn ignored_ids_survive_cached_discovery() {
    let db = Memory::default();
    let configs = [RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into(), "b".into()], program: None }];
    let row = Row::new(WT, "file", "hash");
    db.save_inventory("r:a", "k", std::slice::from_ref(&row), &[], &["r:a/unit/lib::skip".into()]).unwrap();
    let runner = Fake { rows: vec![row], ignored: vec!["r:b/unit/lib::other".into()], ..Default::default() };
    for expected in [vec!["r:b"], vec![]] {
        let (tests, listed, ignored, _) = discover_all(&configs, &|_| &runner, &|_| {}, &|r| r.hash.clone(), &db).unwrap();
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
    let runner = Fake { listing_error: Some(cjin_runner::ListingError::Fatal("build failed: missing feature".into())), ..Default::default() };
    let (_, _, _, refused) = discover_all(&configs, &|_| &runner, &|_| {}, &|_| "-".into(), &db).unwrap();
    assert_eq!(refused.fatal.as_deref(), Some("1:r:t tests p/a.py, which no longer exists. Delete the test or point it at the new file.\nbuild failed: missing feature"));
    assert_eq!(refused.failed, ["r:p"]);
    assert_eq!(refused.messages, ["r:p: build failed: missing feature"]);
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
        let (_, _, _, refused) = discover_all(&configs, &|_| &runner, &|_| {}, &|_| "present".into(), &db).unwrap();
        assert_eq!(refused.fatal.as_deref(), Some(fatal), "{name}");
        assert_eq!(refused.messages, [message], "{name}");
    }
}

#[test]
fn a_failed_build_listing_is_its_roots_stop_and_is_not_kept() {
    let configs = [RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["p".into()], program: None }];
    let db = Memory::default();
    let reads = vec![Row::new(WT, "p/src/lib.rs", "h"), Row::new(cjin_rows::LIST, "p", "d")];
    let error = cjin_runner::ListingError::Failed { message: "Cargo build failed exit 101: error[E0425]".into(), reads };
    let runner = Fake { listing_error: Some(error), ..Default::default() };
    for call in ["first", "second"] {
        let (tests, listed, _, refused) = discover_all(&configs, &|_| &runner, &|_| {}, &|row| row.hash.clone(), &db).unwrap();
        assert_eq!(refused.fatal.as_deref(), Some("1:Cargo build failed exit 101: error[E0425]"), "{call}");
        assert_eq!(refused.failed, ["r:p"], "{call}");
        assert_eq!(refused.messages, ["r:p: Cargo build failed exit 101: error[E0425]"], "{call}");
        assert!(tests.is_empty() && listed.is_empty(), "{call}");
        assert!(db.inventories_of("r:p").unwrap().is_empty(), "{call}");
    }
}

#[test]
fn a_deadline_faults_its_root_and_the_bound_ends_the_call() {
    let db = Memory::default();
    let configs = [
        RunnerConfig { name: "s".into(), kind: "swift".into(), roots: vec!["a".into()], program: None },
        RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["b".into()], program: None },
    ];
    let error = "4:swift build was stopped at the 360 s deadline, with every process it started.";
    let fault = Fake { listing_error: Some(cjin_runner::ListingError::Fatal(error.into())), ..Default::default() };
    let runner = Fake {
        rows: vec![Row::new(WT, "b", "1")],
        results: [("r:b/unit/lib::one".into(), Err(cjin_runner::RunError::unknown("r:b/unit/lib::one")))].into(),
        ..Default::default()
    };
    let discover = || discover_all(
        &configs, &|kind| if kind == "swift" { &fault } else { &runner }, &|_| {}, &|_| "1".into(), &db,
    );
    let (tests, listed, _, refused) = discover().unwrap();
    assert_eq!(refused.failed, ["s:a"]);
    assert_eq!(refused.faulted, [("s:a".to_string(), "swift build was stopped at the 360 s deadline, with every process it started.".to_string())]);
    assert!(refused.messages.is_empty());
    assert!(refused.fatal.is_none());
    assert_eq!(tests.iter().map(|test| test.id.as_str()).collect::<Vec<_>>(), ["r:b/unit/lib::one"]);
    assert_eq!(listed, ["r:b"]);
    assert!(db.inventories_of("s:a").unwrap().is_empty());
    cjin_runner::bound_invocation(std::time::Instant::now());
    assert_eq!(discover().unwrap_err(), error);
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
    assert_eq!(tests.len(), 1);
    assert_eq!(tests[0].id, "r:current");
    assert_eq!(refused.pending.iter().map(|(test, _)| test.id.as_str()).collect::<Vec<_>>(), ["r:stale"]);
    assert_eq!(refused.failed, ["r:a"]);
    assert_eq!(refused.messages, ["r:a: trace lost"]);
    assert_eq!(db.inventories_of("r:a").unwrap()[0].key, "old");
}

#[test]
fn discover_all_reports_a_failed_listing_without_saving_it() {
    let db = Memory::default();
    let configs = [RunnerConfig { name: "r".into(), kind: "pytest".into(), roots: vec!["p".into()], program: None }];
    let runner = Fake {
        listing_error: Some(cjin_runner::ListingError::Failed {
            message: "3:collection failed".into(), reads: vec![Row::new(WT, "p/input", "1")],
        }),
        ..Default::default()
    };
    let (_, _, _, refused) = discover_all(&configs, &|_| &runner, &|_| {}, &|_| "1".into(), &db).unwrap();
    assert_eq!(refused.fatal.as_deref(), Some("1:collection failed"));
    assert_eq!(refused.failed, ["r:p"]);
    assert!(db.inventories_of("r:p").unwrap().is_empty());
}

#[test]
fn kept_failure_requires_current_tracked_reads_and_no_answering_success() {
    let configs = [RunnerConfig { name: "r".into(), kind: "pytest".into(), roots: vec!["p".into()], program: None }];
    let reads = vec![Row::new(WT, "p/input", "1")];
    let runner = Fake {
        listing_error: Some(cjin_runner::ListingError::Failed { message: "3:collection failed".into(), reads: reads.clone() }),
        ..Default::default()
    };
    for (case, hash, tracked, expected) in [
        ("failure", "1", true, Some("3:collection failed")),
        ("both", "1", true, None),
        ("changed", "2", true, None),
        ("untracked", "1", false, None),
        ("empty", "1", true, None),
    ] {
        let db = Memory::default();
        if case != "empty" {
            discover_listed(&configs, &|_| &runner, &|_| {}, &|_| "1".into(), &|_| true, &db).unwrap();
        }
        if case == "both" {
            db.save_inventory("r:p", "success", &reads, &["r:t".into()], &[]).unwrap();
        }
        let answer = cjin_discovery::kept_failure(&db, "r:p", &|_| hash.into(), &|_| tracked).unwrap();
        assert_eq!(answer.as_deref(), expected, "{case}");
    }
}

#[test]
fn a_failed_listing_is_kept_only_with_tracked_reads() {
    let configs = [RunnerConfig { name: "py".into(), kind: "pytest".into(), roots: vec!["tests/archive_fixture.py".into()], program: None }];
    let source = "py:tests/archive_fixture.py";
    let fixture = Row::new(WT, "tests/archive_fixture.py", "1");
    let lab = Row::new(WT, "lab/refuse_if_training.py", "1");
    let message = "3:tests/archive_fixture.py: collection failed";
    let stop = "1:tests/archive_fixture.py: collection failed";
    let rows: [(&str, Vec<Row>, bool); 3] =
        [("traced reads", vec![fixture.clone()], true), ("no reads", vec![], false), ("an untracked read", vec![fixture.clone(), lab], false)];
    for (case, reads, kept) in rows {
        let db = Memory::default();
        let here = |name: &str| name != "lab/refuse_if_training.py";
        let failing = Fake { listing_error: Some(cjin_runner::ListingError::Failed { message: message.into(), reads }), ..Default::default() };
        let (_, listed, _, refused) = discover_listed(&configs, &|_| &failing, &|_| {}, &|_| "1".into(), &here, &db).unwrap();
        assert!(listed.is_empty(), "{case}");
        assert_eq!(refused.failed, [source], "{case}");
        assert_eq!(refused.messages, ["py:tests/archive_fixture.py: tests/archive_fixture.py: collection failed"], "{case}");
        assert_eq!(refused.fatal.as_deref(), Some(stop), "{case}");
        assert_eq!(db.inventories_of(source).unwrap().len(), usize::from(kept), "{case}");
        assert_eq!(refused.untracked.len(), usize::from(case == "an untracked read"), "{case}: {:?}", refused.untracked);
        assert!(matching_inventory(&db, source, &|_| "1".into(), &|_| true).unwrap().is_none(), "{case}");
        let fixed = Fake { rows: vec![fixture.clone()], ..Default::default() };
        let elsewhere = |_: &str| true;
        let (_, listed, _, refused) = if kept {
            discover_listed(&configs, &|_| panic!("{case}: a kept failure was listed again"), &|_| {}, &|_| "1".into(), &elsewhere, &db)
        } else {
            discover_listed(&configs, &|_| &fixed, &|_| {}, &|_| "1".into(), &elsewhere, &db)
        }
        .unwrap();
        assert_eq!(listed.is_empty(), kept, "{case}");
        assert_eq!(refused.fatal.as_deref(), kept.then_some(stop), "{case}");
        if kept {
            let (_, listed, _, refused) = discover_listed(&configs, &|_| &fixed, &|_| {}, &|_| "2".into(), &elsewhere, &db).unwrap();
            assert_eq!(listed, [source], "{case}: a changed read lists afresh");
            assert!(refused.fatal.is_none(), "{case}");
        }
    }
}

#[test]
fn adding_a_file_invalidates_a_failed_listing() {
    let configs = [RunnerConfig { name: "rs".into(), kind: "cargo".into(), roots: vec!["p".into()], program: None }];
    let db = Memory::default();
    for (hash, message) in [("h1", "first"), ("h2", "second")] {
        let reads = vec![Row::new(WT, "p/Cargo.toml", "1"), Row::new(LIST, "p", hash)];
        let runner = Fake { listing_error: Some(ListingError::Failed { message: message.into(), reads }), ..Default::default() };
        let current = |row: &Row| if row.kind == LIST { hash.into() } else { "1".into() };
        let (_, _, _, refused) = discover_listed(&configs, &|_| &runner, &|_| {}, &current, &|_| true, &db).unwrap();
        assert_eq!(refused.fatal.as_deref(), Some(format!("1:{message}").as_str()), "{hash}");
        assert!(!db.inventories_of("rs:p").unwrap().is_empty());
    }
    let current = |row: &Row| if row.kind == LIST { "h2".into() } else { "1".into() };
    let (_, _, _, refused) = discover_listed(&configs, &|_| panic!("listed again"), &|_| {}, &current, &|_| true, &db).unwrap();
    assert_eq!(refused.fatal.as_deref(), Some("1:second"));
}

#[test]
fn a_missing_tool_or_failure_without_reads_lists_again() {
    let configs = [RunnerConfig { name: "rs".into(), kind: "cargo".into(), roots: vec!["p".into()], program: None }];
    for error in [ListingError::Fatal("3:cargo is not installed".into()), ListingError::Failed { message: "build failed".into(), reads: vec![] }] {
        let db = Memory::default();
        let failing = Fake { listing_error: Some(error), ..Default::default() };
        let (_, _, _, refused) = discover_listed(&configs, &|_| &failing, &|_| {}, &|_| "1".into(), &|_| true, &db).unwrap();
        assert_eq!(refused.failed, ["rs:p"]);
        assert!(db.inventories_of("rs:p").unwrap().is_empty());
        let fixed = Fake::default();
        let (_, listed, _, _) = discover_listed(&configs, &|_| &fixed, &|_| {}, &|_| "1".into(), &|_| true, &db).unwrap();
        assert_eq!(listed, ["rs:p"]);
    }
}

#[test]
fn inventory_requires_matching_tracked_reads() {
    for (name, hash, tracked, expected) in [("p/input", "abc", false, None), ("p/input", "abc", true, Some("saved")), ("p/dir", "d", false, Some("saved"))] {
        let db = Memory::default();
        db.save_inventory("r:p", "saved", &[Row::new(WT, name, hash)], &[], &[]).unwrap();
        let found = matching_inventory(&db, "r:p", &|_| hash.into(), &|_| tracked).unwrap();
        assert_eq!(found.as_ref().map(|inv| inv.key.as_str()), expected, "{name} tracked={tracked}");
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
