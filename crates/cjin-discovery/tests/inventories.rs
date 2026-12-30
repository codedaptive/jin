// codechi:test rit
use cjin_cases::RunnerConfig;
use cjin_discovery::{discover_picked, matching_inventory, MissingStore};
use cjin_rows::{Row, WT};
use cjin_store::{Deadline, Inventories};
use runner_fake::Fake;
use store_memory::Memory;

#[test]
fn empty_and_stale_inventories_cannot_answer() {
    let db = Memory::default();
    db.save_inventory_needing("r:p", "empty", &[], &["r:bad".into()], &[], None, &[("r:bad".into(), "p/test_bad.py".into())]).unwrap();
    db.save_inventory_needing("r:p", "old", &[Row::new(WT, "p", "1")], &[], &[], None, &[]).unwrap();
    assert!(matching_inventory(&db, "r:p", &|_| "2".into()).unwrap().is_none());
    assert_eq!(matching_inventory(&db, "r:p", &|_| "1".into()).unwrap().unwrap().key, "old");
}
#[test]
fn relists_only_changed_roots() {
    let db = Memory::default();
    let configs = [RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into(), "b".into()], program: None }];
    let runner = Fake { rows: vec![Row::new(WT, "b", "new")], ..Fake::default() };
    db.save_inventory_needing("r:a", "match", &[Row::new(WT, "a", "new")], &["r:a/unit/lib::one".into()], &[], None,
        &[("r:a/unit/lib::one".into(), "a/src/lib.rs".into())]).unwrap();
    let (tests, listed, _, _) = discover_picked(
        &configs, &configs, &|_| &runner, &|roots| assert_eq!(roots, ["b"]), &|_| "new".into(), &MissingStore::new(&db), &|_| false,
    ).unwrap();
    assert_eq!(tests[0].id, "r:a/unit/lib::one");
    assert_eq!(listed, ["r:b"]);
    let (_, listed, _, _) = discover_picked(
        &configs, &configs, &|_| panic!("cached test listed"), &|roots| assert!(roots.is_empty()),
        &|_| "new".into(), &MissingStore::new(&db), &|_| false,
    ).unwrap();
    assert!(listed.is_empty());
}

#[test]
fn failed_root_cannot_use_a_matching_inventory() {
    use cjin_cases::TestCase;
    use cjin_runner::{Chain, Discovery, ListingError, RunError, Runner, TestRun};

    struct RunnerForB;
    impl Runner for RunnerForB {
        fn tool_versions(&self, _: &RunnerConfig, _: &std::path::Path) -> Option<Vec<(String, String)>> { None }
        fn list(&self, _: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
            assert_eq!(root, "b");
            Ok(Discovery { tests: vec!["r:b/unit/lib::two".into()], rows: vec![Row::new(WT, "b", "new")], ..Discovery::default() })
        }
        fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> { unreachable!() }
        fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> { unreachable!() }
        fn chain(&self, _: &TestCase) -> Chain { unreachable!() }
    }

    let db = Memory::default();
    let configs = [RunnerConfig {
        name: "r".into(), kind: "cargo".into(), program: None,
        roots: vec![cjin_cases::TestRoot { path: "a".into(), failed: Some("1:error: failed to parse manifest at `a/Cargo.toml`".into()) }, "b".into()],
    }];
    db.save_inventory_needing("r:a", "match", &[Row::new(WT, "a", "new")], &["r:a/unit/lib::one".into()], &[], None,
        &[("r:a/unit/lib::one".into(), "a/src/lib.rs".into())]).unwrap();
    let (tests, _, _, refused) = discover_picked(
        &configs, &configs, &|_| &RunnerForB, &|roots| assert!(!roots.iter().any(|root| root == "a")),
        &|_| "new".into(), &MissingStore::new(&db), &|_| false,
    ).unwrap();
    assert!(!tests.iter().any(|test| test.id == "r:a/unit/lib::one"));
    assert!(refused.failed.iter().any(|source| source == "r:a"));
    assert!(refused.fatal.iter().chain(&refused.messages).any(|text| text.contains("failed to parse manifest")));
    assert!(tests.iter().any(|test| test.id == "r:b/unit/lib::two"));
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
    let (tests, listed, _, _) = discover_picked(
        &configs, &configs, &|_| &runner, &|roots| assert_eq!(roots, ["a"]), &|_| "new".into(), &MissingStore::new(&db), &|_| false,
    ).unwrap();
    assert_eq!(tests.iter().map(|test| test.id.as_str()).collect::<Vec<_>>(), ["r:a/unit/lib::one", "r:a/unit/lib::two"]);
    assert_eq!(listed, ["r:a"]);
}

#[test]
fn ignored_ids_survive_cached_discovery() {
    let db = Memory::default();
    let configs = [RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into(), "b".into()], program: None }];
    let row = Row::new(WT, "file", "hash");
    db.save_inventory_needing("r:a", "k", &[row.clone()], &[], &["r:a/unit/lib::skip".into()], None, &[]).unwrap();
    let runner = Fake { rows: vec![row], ignored: vec!["r:b/unit/lib::other".into()], ..Default::default() };
    for expected in [vec!["r:b"], vec![]] {
        let (tests, listed, ignored, _) = discover_picked(
            &configs, &configs, &|_| &runner, &|_| {}, &|r| r.hash.clone(), &MissingStore::new(&db), &|_| false,
        ).unwrap();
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
    db.save_inventory_needing("r:p", "k", &rows, &["r:t".into()], &[], None, &[("r:t".into(), "p/test_t.py".into())]).unwrap();
    db.save_run(&SavedRun {
        test: "r:t",
        key: "k",
        rows: &rows,
        duration_ms: Some(1),
        platform: "p",
        outcome: "pass",
        reason: None,
        output: "",
        caller: "test",
        group: None,
    }, &[])
    .unwrap();
    for (name, listed, fatal) in [
        ("build stop", "1:build failed: missing feature",
         "1:r:t tests p/a.py, which no longer exists. Delete the test or point it at the new file.\nbuild failed: missing feature"),
        ("not a build failure", "build failed: missing feature",
         "1:build failed: missing feature"),
    ] {
        let runner = Fake { listing_error: Some(cjin_runner::ListingError::Fatal(listed.into())), ..Default::default() };
        let (_, _, _, refused) = discover_picked(
            &configs, &configs, &|_| &runner, &|_| {}, &|_| "-".into(), &MissingStore::new(&db), &|_| false,
        ).unwrap();
        assert_eq!(refused.fatal.as_deref(), Some(fatal), "{name}");
        assert_eq!(refused.failed, ["r:p"], "{name}");
        assert_eq!(refused.messages, [format!("r:p: {listed}")], "{name}");
    }
    for (name, listed, fatal, messages, faulted) in [
        ("untagged refusal", "3:listing unavailable",
         Some("1:listing unavailable"), vec!["r:p: listing unavailable"], vec![]),
        ("named fault", "3:cargo is not installed\ntool fault: tool-missing; slower path: cargo installed, then the same command",
         None, vec![], vec![("r:p", "cargo is not installed\ntool fault: tool-missing; slower path: cargo installed, then the same command")]),
        ("build stop", "1:build failed: error[E0425]", Some("1:build failed: error[E0425]"), vec!["r:p: 1:build failed: error[E0425]"], vec![]),
    ] {
        let db = Memory::default();
        let runner = Fake { listing_error: Some(cjin_runner::ListingError::Fatal(listed.into())), ..Default::default() };
        let (_, _, _, refused) = discover_picked(
            &configs, &configs, &|_| &runner, &|_| {}, &|_| "present".into(), &MissingStore::new(&db), &|_| false,
        ).unwrap();
        assert_eq!(refused.fatal.as_deref(), fatal, "{name}");
        assert_eq!(refused.messages, messages, "{name}");
        assert_eq!(refused.faulted.iter().map(|(source, text)| (source.as_str(), text.as_str())).collect::<Vec<_>>(), faulted, "{name}");
    }
}

#[test]
fn a_listing_cut_by_the_bound_is_a_stop_never_a_fault() {
    let db = Memory::default();
    let configs = [RunnerConfig { name: "s".into(), kind: "swift".into(), roots: vec!["a".into()], program: None }];
    db.save_inventory_needing("s:a", "old", &[Row::new(WT, "a/test.swift", "old")], &["s:a/test.swift::M/test".into()], &[], None,
        &[("s:a/test.swift::M/test".into(), "a/test.swift".into())]).unwrap();
    let runner = Fake {
        listing_error: Some(cjin_runner::ListingError::from(cjin_runner::stopped_fault(
            cjin_runner::StopKind::Bound, "swift build",
        ))),
        ..Default::default()
    };
    let (_, _, _, refused) = discover_picked(
        &configs, &configs, &|_| &runner, &|_| {}, &|_| "1".into(), &MissingStore::new(&db), &|_| false,
    ).unwrap();
    assert!(refused.faulted.is_empty());
    assert!(refused.fatal.is_none());
    assert_eq!(refused.stopped, Some(("s:a".to_string(), "swift build was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.".to_string(), cjin_runner::StopKind::Bound)));
    assert_eq!(refused.messages, ["s:a: swift build was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none."]);
}

#[test]
fn a_told_stop_during_a_listing_ends_the_call_as_the_stop() {
    let db = Memory::default();
    let configs = [
        RunnerConfig { name: "s".into(), kind: "swift".into(), roots: vec!["a".into()], program: None },
        RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["b".into()], program: None },
    ];
    db.save_inventory_needing("s:a", "old", &[Row::new(WT, "a", "old")], &["s:a/stale".into()], &[], None,
        &[("s:a/stale".into(), "a/Tests/Stale.swift".into())]).unwrap();
    let stopped = Fake {
        listing_error: Some(cjin_runner::ListingError::Pending { faults: vec![],
            message: cjin_runner::told_to_stop("swift package describe"),
            tracer_reason: None,
            tests: vec![],
            stop: Some(cjin_runner::StopKind::Ended),
            unkept: None,
        }),
        ..Default::default()
    };
    let runner = Fake { rows: vec![Row::new(WT, "b", "1")], ..Default::default() };
    let (_, _, _, refused) = discover_picked(
        &configs, &configs, &|kind| if kind == "swift" { &stopped } else { &runner },
        &|_| {}, &|_| "1".into(), &MissingStore::new(&db), &|_| false,
    ).unwrap();
    assert_eq!(refused.stopped, Some(("s:a".to_string(), "swift package describe was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.".to_string(), cjin_runner::StopKind::Ended)));
    assert_eq!(refused.failed, ["s:a"]);
    assert_eq!(refused.messages, ["s:a: swift package describe was stopped, with every process it started, because Jin was told to stop; it runs again on the next call."]);
    assert!(refused.faulted.is_empty());
    assert!(refused.fatal.is_none());
    assert!(refused.pending.is_empty());
    assert!(db.inventories_of("r:b").unwrap().is_empty());
    assert_eq!(db.inventories_of("s:a").unwrap().iter().map(|inventory| inventory.key.as_str()).collect::<Vec<_>>(), ["old"]);
}

#[test]
fn a_trace_fault_runs_listed_tests_without_pending_or_saving_inventory() {
    let db = Memory::default();
    let configs = [RunnerConfig { name: "r".into(), kind: "pytest".into(), roots: vec!["a".into(), "b".into()], program: None }];
    db.save_inventory_needing("r:a", "old", &[Row::new(WT, "a", "old")], &["r:stale".into()], &[], None,
        &[("r:stale".into(), "a/test_stale.py".into())]).unwrap();
    db.save_inventory_needing("r:b", "match", &[Row::new(WT, "b", "now")], &["r:current".into()], &[], None,
        &[("r:current".into(), "b/test_current.py".into())]).unwrap();
    let error = cjin_runner::ListingError::Pending { faults: vec![], stop: None,
        message: "trace lost".into(), tracer_reason: Some("trace lost".into()), tests: vec!["r:a/test_sample.py::test_listed".into()],
        unkept: None,
    };
    let runner = Fake { listing_error: Some(error), ..Default::default() };
    let (tests, listed, _, refused) = discover_picked(
        &configs, &configs, &|_| &runner, &|_| {}, &|_| "now".into(), &MissingStore::new(&db), &|_| false,
    ).unwrap();
    assert!(listed.is_empty());
    assert_eq!(refused.tracer_faulted, ["r:a"]);
    assert!(refused.failed.is_empty());
    assert!(refused.pending.is_empty());
    assert_eq!(tests.iter().map(|test| test.id.as_str()).collect::<Vec<_>>(), ["r:a/test_sample.py::test_listed", "r:current"]);
    assert_eq!(tests[0].kind, cjin_cases::TestKind::Pytest { node: "a/test_sample.py::test_listed".into() });
    assert_eq!(db.inventories_of("r:a").unwrap()[0].key, "old");
}

#[test]
fn discovery_reports_when_a_listing_lost_its_trace() {
    let mut failures = Vec::new();
    for (name, fault, expected, failed) in [
        ("tracer fault", Some(true), &["r:a"][..], &[][..]),
        ("other pending", Some(false), &[], &["r:a"]),
        ("clean", None, &[], &[]),
    ] {
        let result = std::panic::catch_unwind(|| {
            let db = Memory::default();
            let configs = [RunnerConfig { name: "r".into(), kind: "pytest".into(), roots: vec!["a".into()], program: None }];
            let runner = Fake {
                listing_error: fault.map(|tracer_fault| cjin_runner::ListingError::Pending { faults: vec![], stop: None,
                    message: "listing incomplete".into(), tracer_reason: tracer_fault.then(|| "listing incomplete".into()), tests: vec![],
                    unkept: None,
                }),
                ..Default::default()
            };
            let (_, _, _, refused) = discover_picked(
                &configs, &configs, &|_| &runner, &|_| {}, &|_| "1".into(), &MissingStore::new(&db), &|_| false,
            ).unwrap();
            assert_eq!(refused.tracer_faulted, expected, "{name}");
            assert_eq!(refused.failed, failed, "{name}");
        });
        if result.is_err() {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
