// codechi:test rit
use cjin_cases::RunnerConfig;
use cjin_discovery::{discover_all, matching_inventory};
use cjin_rows::{Row, WT};
use cjin_store::{Deadline, Inventories, Unusable};
use runner_fake::Fake;
use store_memory::Memory;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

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
    let (tests, listed, _, _) = discover_all(&configs, &|_| &runner, &|roots| assert_eq!(roots, ["b"]), &|_| "new".into(), &db, &|| Duration::ZERO).unwrap();
    assert_eq!(tests[0].id, "r:a/unit/lib::one");
    assert_eq!(listed, ["r:b"]);
    let (_, listed, _, _) =
        discover_all(&configs, &|_| panic!("cached test listed"), &|roots| assert!(roots.is_empty()), &|_| "new".into(), &db, &|| Duration::ZERO).unwrap();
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
        discover_all(&configs, &|_| &runner, &|roots| assert_eq!(roots, ["a"]), &|_| "new".into(), &db, &|| Duration::ZERO).unwrap();
    assert_eq!(tests.iter().map(|test| test.id.as_str()).collect::<Vec<_>>(), ["r:a/unit/lib::one", "r:a/unit/lib::two"]);
    assert_eq!(listed, ["r:a"]);
    assert!(Unusable::of(refused.store.as_deref().unwrap()).is_some());
}

#[test]
fn ignored_ids_survive_cached_discovery() {
    let db = Memory::default();
    let configs = [RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into(), "b".into()], program: None }];
    let row = Row::new(WT, "file", "hash");
    db.save_inventory("r:a", "k", &[row.clone()], &[], &["r:a/unit/lib::skip".into()]).unwrap();
    let runner = Fake { rows: vec![row], ignored: vec!["r:b/unit/lib::other".into()], ..Default::default() };
    for expected in [vec!["r:b"], vec![]] {
        let (tests, listed, ignored, _) = discover_all(&configs, &|_| &runner, &|_| {}, &|r| r.hash.clone(), &db, &|| Duration::ZERO).unwrap();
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
        let (_, _, _, refused) = discover_all(&configs, &|_| &runner, &|_| {}, &|_| "-".into(), &db, &|| Duration::ZERO).unwrap();
        assert_eq!(refused.fatal.as_ref().map(|(s, m)| (s.as_str(), m.as_str())), Some(("r:p", fatal)), "{name}");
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
        let (_, _, _, refused) = discover_all(&configs, &|_| &runner, &|_| {}, &|_| "present".into(), &db, &|| Duration::ZERO).unwrap();
        assert_eq!(refused.fatal.as_ref().map(|(s, m)| (s.as_str(), m.as_str())), Some(("r:p", fatal)), "{name}");
        assert_eq!(refused.messages, [message], "{name}");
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
        &configs, &|kind| if kind == "swift" { &fault } else { &runner }, &|_| {}, &|_| "1".into(), &db, &|| Duration::ZERO,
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
        &configs, &|kind| if kind == "swift" { &stopped } else { &runner }, &|_| {}, &|_| "1".into(), &db, &|| Duration::ZERO,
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
    db.save_inventory("r:b", "match", &[Row::new(WT, "b", "now")], &["r:current".into()], &[]).unwrap();
    let error = cjin_runner::ListingError::Pending { message: "trace lost".into(), tracer_fault: true, tests: vec![] };
    let runner = Fake { listing_error: Some(error), ..Default::default() };
    let (tests, listed, _, refused) = discover_all(&[config], &|_| &runner, &|_| {}, &|_| "now".into(), &db, &|| Duration::ZERO).unwrap();
    assert!(listed.is_empty());
    assert_eq!(tests.len(), 1);
    assert_eq!(tests[0].id, "r:current");
    assert_eq!(refused.pending[0].0.id, "r:stale");
    assert_eq!(refused.pending[0].1, ["r:a: trace lost"]);
    assert_eq!(db.inventories_of("r:a").unwrap()[0].key, "old");
}

#[test]
fn discovery_reports_when_a_listing_lost_its_trace() {
    let mut failures = Vec::new();
    for (name, fault, expected) in [
        ("tracer fault", Some(true), Some(Duration::from_secs(10))),
        ("other pending", Some(false), None),
        ("clean", None, None),
    ] {
        let result = std::panic::catch_unwind(|| {
            let db = Memory::default();
            let configs = [
                RunnerConfig { name: "r".into(), kind: "pytest".into(), roots: vec!["a".into()], program: None },
                RunnerConfig { name: "c".into(), kind: "cargo".into(), roots: vec!["b".into()], program: None },
            ];
            let runner = Fake {
                listing_error: fault.map(|tracer_fault| cjin_runner::ListingError::Pending {
                    message: "listing incomplete".into(), tracer_fault, tests: vec![],
                }),
                ..Default::default()
            };
            let cargo = Fake { rows: vec![Row::new(WT, "b", "1")], ..Default::default() };
            let seconds = AtomicU64::new(0);
            let (_, _, _, refused) = discover_all(
                &configs, &|kind| {
                    seconds.fetch_add(10, Ordering::SeqCst);
                    if kind == "pytest" { &runner } else { &cargo }
                }, &|_| {}, &|_| "1".into(), &db, &|| Duration::from_secs(seconds.load(Ordering::SeqCst)),
            ).unwrap();
            assert_eq!(refused.untraced, expected, "{name}");
        });
        if result.is_err() {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
