// codechi:test rit
use cjin_cases::RunnerConfig;
use cjin_discovery::{discover_all, discover_picked, matching_inventory};
use cjin_rows::{Row, WT};
use cjin_store::{Deadline, History, Inventories, Unusable};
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
    db.save_inventory("r:a", "k", &[row.clone()], &[], &["r:a/unit/lib::skip".into()]).unwrap();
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
        ("untagged refusal", "listing unavailable",
         "4:listing unavailable\ntool fault: internal; slower path: the tests run by their own tool, without Jin", "r:p: listing unavailable"),
        ("leading 3 is preserved", "3:listing unavailable",
         "4:3:listing unavailable\ntool fault: internal; slower path: the tests run by their own tool, without Jin", "r:p: 3:listing unavailable"),
        ("named fault", "cargo is not installed\ntool fault: tool-missing; slower path: cargo installed, then the same command",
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
fn pending_listing_of_a_gone_file_stops_only_when_picked() {
    use cjin_store::{Observations, SavedRun};
    let mut failed = Vec::new();
    for picked in [false, true] {
        let result = std::panic::catch_unwind(|| {
            let db = Memory::default();
            let configs = [RunnerConfig { name: "r".into(), kind: "pytest".into(), roots: vec!["p".into()], program: None }];
            let rows = [Row::new(WT, "p/a.py", "old")];
            db.save_inventory("r:p", "k", &rows, &["r:t".into()], &[]).unwrap();
            db.save_run(&SavedRun {
                test: "r:t", key: "k", rows: &rows, duration_ms: 1, platform: "p", outcome: "pass",
                output: "", caller: "test", group: None,
            }).unwrap();
            let runner = Fake {
                listing_error: Some(cjin_runner::ListingError::Pending { message: "boom".into(), tracer_fault: false, tests: vec![] }),
                ..Default::default()
            };
            let (_, _, _, refused) = discover_picked(
                &configs, &|_| &runner, &|_| {}, &|_| cjin_rows::ABSENT.into(), &db, &|test| picked && test == "r:t",
            ).unwrap();
            assert_eq!(refused.failed, ["r:p"], "picked={picked}");
            if picked {
                assert_eq!(refused.fatal.as_deref(), Some("1:r:t tests p/a.py, which no longer exists. Delete the test or point it at the new file.\nboom"), "picked={picked}");
                assert!(!refused.findings.iter().any(|line| line.contains("r:t tests p/a.py, which no longer exists")), "picked={picked}: {:?}", refused.findings);
            } else {
                assert_eq!(refused.fatal, None, "picked={picked}");
                assert_eq!(refused.findings, ["r:t tests p/a.py, which no longer exists. Delete the test or point it at the new file.\nboom"], "picked={picked}");
            }
        });
        if result.is_err() {
            failed.push(picked);
        }
    }
    assert!(failed.is_empty(), "failed rows, picked: {failed:?}");
}

#[test]
fn a_listing_timeout_faults_only_its_root_even_after_the_invocation_deadline() {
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
    let (tests, _, _, after) = discover().unwrap();
    assert_eq!(after.faulted, refused.faulted);
    assert!(after.bounded.is_empty());
    assert_eq!(tests[0].id, "r:b/unit/lib::one");
}

#[test]
fn fatal_stop_without_a_stop_request_ends_discovery() {
    assert!(!cjin_runner::stop_requested());
    let config = RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into(), "b".into()], program: None };
    let message = cjin_runner::told_to_stop("cargo test");
    let runner = Fake { listing_error: Some(cjin_runner::ListingError::Fatal(format!("4:{message}"))), ..Default::default() };
    let (_, _, _, refused) = discover_all(&[config], &|_| &runner, &|_| {}, &|_| "1".into(), &Memory::default()).unwrap();
    assert_eq!(refused.stopped, Some(("r:a".into(), message)));
    assert_eq!(refused.visited, ["r:a"]);
    assert!(refused.faulted.is_empty());
    assert!(refused.fatal.is_none());
}

#[test]
fn fatal_stop_keeps_an_earlier_listing_fault() {
    let configs = [
        RunnerConfig { name: "s".into(), kind: "swift".into(), roots: vec!["a".into()], program: None },
        RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["b".into()], program: None },
    ];
    let timeout = "swift build was stopped at the 360 s deadline, with every process it started.";
    let fault = Fake { listing_error: Some(cjin_runner::ListingError::Fatal(format!("4:{timeout}"))), ..Default::default() };
    let message = cjin_runner::told_to_stop("cargo test");
    let stop = Fake { listing_error: Some(cjin_runner::ListingError::Fatal(format!("4:{message}"))), ..Default::default() };
    let (_, _, _, refused) = discover_all(
        &configs, &|kind| if kind == "swift" { &fault } else { &stop }, &|_| {}, &|_| "1".into(), &Memory::default(),
    ).unwrap();
    assert_eq!(refused.faulted, [("s:a".into(), timeout.into())]);
    assert_eq!(refused.stopped, Some(("r:b".into(), message)));
}

#[test]
fn a_told_stop_during_a_listing_ends_the_call_as_the_stop() {
    for tracer_fault in [false, true] {
        let db = Memory::default();
        let configs = [
            RunnerConfig { name: "s".into(), kind: "swift".into(), roots: vec!["a".into()], program: None },
            RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["b".into()], program: None },
        ];
        db.save_inventory("s:a", "old", &[Row::new(WT, "a", "old")], &["s:a/stale".into()], &[]).unwrap();
        let stopped = Fake {
            listing_error: Some(cjin_runner::ListingError::Pending {
                message: cjin_runner::told_to_stop("swift package describe"),
                tracer_fault,
                tests: vec![],
            }),
            ..Default::default()
        };
        let runner = Fake { rows: vec![Row::new(WT, "b", "1")], ..Default::default() };
        let (_, _, _, refused) = discover_all(
            &configs, &|kind| if kind == "swift" { &stopped } else { &runner }, &|_| {}, &|_| "1".into(), &db,
        ).unwrap();
        assert_eq!(refused.stopped, Some(("s:a".to_string(), "swift package describe was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.".to_string())), "{tracer_fault}");
        assert_eq!(refused.failed, ["s:a"], "{tracer_fault}");
        assert!(refused.tracer_faulted.is_empty(), "{tracer_fault}");
        assert_eq!(refused.messages, ["s:a: swift package describe was stopped, with every process it started, because Jin was told to stop; it runs again on the next call."]);
        assert!(refused.faulted.is_empty());
        assert!(refused.fatal.is_none());
        assert!(refused.pending.is_empty());
        assert!(db.inventories_of("r:b").unwrap().is_empty());
        assert_eq!(db.inventories_of("s:a").unwrap().iter().map(|inventory| inventory.key.as_str()).collect::<Vec<_>>(), ["old"]);
    }
}

#[test]
fn a_bound_listing_leaves_stored_tests_pending() {
    check_bound_listing(|message| cjin_runner::ListingError::Pending { message, tracer_fault: false, tests: vec![] });
}

#[test]
fn a_fatal_bound_listing_leaves_stored_tests_pending() {
    check_bound_listing(|message| cjin_runner::ListingError::Fatal(format!("4:{message}")));
}

fn check_bound_listing(error: impl FnOnce(String) -> cjin_runner::ListingError) {
    let db = Memory::default();
    let config = RunnerConfig { name: "r".into(), kind: "pytest".into(), roots: vec!["a".into()], program: None };
    db.save_inventory("r:a", "old", &[Row::new(WT, "a/test.py", "old")], &["r:a/test.py::test_one".into()], &[]).unwrap();
    let message = "a listing was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.";
    let runner = Fake {
        listing_error: Some(error(message.into())),
        ..Default::default()
    };
    let (_, _, _, refused) = discover_all(&[config], &|_| &runner, &|_| {}, &|_| "now".into(), &db).unwrap();
    assert!(refused.failed.is_empty(), "{:?}", refused.failed);
    assert_eq!(refused.bounded, ["r:a"]);
    assert_eq!(refused.stopped, None);
    assert_eq!(refused.pending.len(), 1);
    assert_eq!(refused.pending[0].0.id, "r:a/test.py::test_one");
    assert_eq!(refused.pending[0].1, [format!("r:a: {message}")]);
}

#[test]
fn a_tracer_fault_listing_is_used_for_its_call_and_never_kept() {
    let db = Memory::default();
    let config = RunnerConfig { name: "r".into(), kind: "pytest".into(), roots: vec!["a".into(), "b".into()], program: None };
    db.save_inventory("r:a", "old", &[Row::new(WT, "a", "old")], &["r:stale".into()], &[]).unwrap();
    db.save_inventory("r:b", "match", &[Row::new(WT, "b", "now")], &["r:current".into()], &[]).unwrap();
    let error = cjin_runner::ListingError::Pending { message: "trace lost".into(), tracer_fault: true, tests: vec!["r:a1".into()] };
    let runner = Fake { listing_error: Some(error), ..Default::default() };
    let (tests, listed, ignored, refused) = discover_all(&[config], &|_| &runner, &|_| {}, &|_| "now".into(), &db).unwrap();
    assert_eq!(tests.iter().map(|test| test.id.as_str()).collect::<Vec<_>>(), ["r:a1", "r:current"]);
    assert!(listed.is_empty());
    assert!(ignored.is_empty());
    assert!(refused.pending.is_empty());
    assert!(refused.failed.is_empty());
    assert_eq!(refused.messages, ["r:a: trace lost"]);
    assert_eq!(refused.tracer_faulted, ["r:a"]);
    assert!(!db.findings().unwrap().iter().any(|(kind, note)| kind == "listing" && note.starts_with("r:a\t")));
    let inventories = db.inventories_of("r:a").unwrap();
    assert_eq!(inventories.len(), 1);
    assert_eq!(inventories[0].key, "old");
}
