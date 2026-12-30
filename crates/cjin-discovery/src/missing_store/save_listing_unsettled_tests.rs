use super::MissingStore;
use crate::draft_inventory::DraftInventory;
use crate::draft_outcome::DraftOutcome;
use crate::listing_attempt::ListingAttempt;
use cjin_rows::{Row, WT};
use cjin_runner::BuildRecords;
use cjin_store::{BuildReads, CallKind, CallStart, History, Inventories, RunSettlement, StagedRun, UnsettledListing, UnsettledListingNote, UnsettledRun};
use std::cell::Cell;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use store_memory::Memory;

struct FailingSettlement(AtomicUsize);

impl RunSettlement for FailingSettlement {
    fn save_runs_unsettled(&self, _: UnsettledRun<'_>) -> Result<StagedRun, String> { unreachable!() }
    fn withdraw_run(&self, _: &str) -> Result<(), String> { unreachable!() }
    fn settle_call(&self) -> Result<(), String> { unreachable!() }
    fn save_listing_unsettled(&self, _: UnsettledListing<'_>) -> Result<String, String> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Err("4:disk full".into())
    }
    fn withdraw_listing(&self, _: &str) -> Result<(), String> { unreachable!() }
}

#[test]
fn save_listing_unsettled_publishes_inventory_and_builds_only_after_settlement() {
    let memory = Memory::default();
    memory.start_call(&CallStart { pid: 123, started_ms: 1000, folder: "/repo".into(), commit: None, kind: CallKind::Prove }).unwrap();
    let store = MissingStore::new(&memory).with_settlement(&memory);
    let rows = vec![Row::new(WT, "Cargo.toml", "v1")];
    let builds = BuildRecords {
        reads: vec![("unit".into(), "artifact".into(), vec![Row::new(WT, "src/lib.rs", "v2")])],
        writes: vec![("unit".into(), vec!["target/bin".into()])],
    };
    let tests = vec!["test-one".into()];
    let ignored = vec!["test-two".into()];
    let files = vec![("test-one".into(), "tests/a.rs".into())];
    let outcome = DraftOutcome::Listed { tests: tests.clone(), ignored: ignored.clone(), test_files: files.clone() };
    let started = (UNIX_EPOCH + Duration::from_secs(90), Instant::now());
    let reads = vec![Row::new(WT, "src/lib.rs", "v2")];
    let attempt = ListingAttempt {
        started,
        ended_at: UNIX_EPOCH + Duration::from_secs(100),
        ended_monotonic: Instant::now(),
        reads: reads.clone(),
        evidence: Default::default(),
        unwatched_link: None,
        builds,
        inventory: Some(DraftInventory { key: "key".into(), rows: rows.clone(), outcome }),
    };
    let note = UnsettledListingNote { identity: &["cargo:a".to_owned()], message: "note" };
    store.save_listing_unsettled("cargo:a", &attempt, note).unwrap();
    let note = UnsettledListingNote { identity: &["cargo:b".to_owned()], message: "note" };
    store.save_listing_unsettled("cargo:b", &attempt, note).unwrap();
    let staged = store.staged.lock().unwrap().clone();
    assert_eq!(staged.len(), 2);
    assert!(!staged[0].id.is_empty());
    assert!(!staged[1].id.is_empty());
    assert_ne!(staged[0].id, staged[1].id);
    assert_eq!(staged[0].source, "cargo:a");
    assert_eq!(staged[1].source, "cargo:b");
    for listing in &staged {
        assert_eq!(listing.started, started);
        assert_eq!(listing.reads, reads);
    }
    memory.withdraw_listing(&staged[1].id).unwrap();
    assert!(store.saved_listings().is_empty());
    assert!(memory.inventories_of("cargo:a").unwrap().is_empty());
    assert_eq!(memory.build_reads("unit", "artifact").unwrap(), None);
    assert_eq!(memory.build_writes("unit").unwrap(), None);
    memory.settle_call().unwrap();
    let inventory = memory.inventories_of("cargo:a").unwrap();
    assert_eq!(inventory.len(), 1);
    assert_eq!(inventory[0].key, "key");
    assert_eq!(inventory[0].rows, rows);
    assert_eq!(inventory[0].tests, tests);
    assert_eq!(inventory[0].ignored, ignored);
    assert_eq!(inventory[0].test_files, files);
    assert!(memory.inventories_of("cargo:b").unwrap().is_empty());
    assert_eq!(memory.build_reads("unit", "artifact").unwrap(), Some(vec![Row::new(WT, "src/lib.rs", "v2")]));
    assert_eq!(memory.build_writes("unit").unwrap(), Some(vec!["target/bin".into()]));
}

#[test]
fn save_listing_unsettled_latches_failure_and_suppresses_later_writes() {
    let memory = Memory::default();
    let failure = FailingSettlement(AtomicUsize::new(0));
    let store = MissingStore::new(&memory).with_settlement(&failure);
    for key in ["first", "second"] {
        let outcome = DraftOutcome::Failed { failure: "listing failed".into() };
        let attempt = ListingAttempt {
            started: (SystemTime::now(), Instant::now()),
            ended_at: UNIX_EPOCH,
            ended_monotonic: Instant::now(),
            reads: vec![],
            evidence: Default::default(),
            unwatched_link: None,
            builds: BuildRecords::default(),
            inventory: Some(DraftInventory { key: key.into(), rows: vec![], outcome }),
        };
        let note = UnsettledListingNote { identity: &["cargo:a".to_owned()], message: "note" };
        store.save_listing_unsettled("cargo:a", &attempt, note).unwrap();
    }
    assert_eq!(failure.0.load(Ordering::SeqCst), 1);
    assert!(store.unusable());
    assert_eq!(store.unusable_reason().as_deref(), Some("disk full"));
    assert!(store.staged.lock().unwrap().is_empty());
    assert!(store.saved_listings().is_empty());
    store.save_inventory_needing("cargo:b", "key", &[], &[], &[], None, &[]).unwrap();
    assert!(memory.inventories_of("cargo:b").unwrap().is_empty());
}

fn discover_picked_note_row(failed: bool, empty_reads: bool, withdraw: bool) {
    let memory = Memory::default();
    let old = (cjin_store::LISTING_NOTE_KIND.to_owned(), "py:a\told-code\t\t{}\told-free".to_owned());
    memory.save_feedback(cjin_store::LISTING_NOTE_KIND, &["py:a".into()], &old.1).unwrap();
    memory.start_call(&CallStart { pid: 123, started_ms: 1000, folder: "/repo".into(), commit: None, kind: CallKind::Prove }).unwrap();
    let store = MissingStore::new(&memory).with_settlement(&memory);
    let runner = crate::discover_picked_staging_tests::Listing {
        failed, empty_reads, listed: Cell::new(0), taken: Cell::new(0),
    };
    let configs = [cjin_cases::RunnerConfig {
        name: "py".into(), kind: "pytest".into(), roots: vec!["a".into()], program: None,
    }];
    let before = Instant::now();
    let (tests, _, _, refused) = crate::discover_picked(
        &configs, &configs, &|_| &runner, &|_| {}, &|_| "v1".into(), &store, &|_| false,
    ).unwrap();
    let after = Instant::now();
    assert_eq!(runner.listed.get(), 1);
    assert_eq!(runner.taken.get(), 1);
    assert!(store.staged.lock().unwrap().is_empty());
    assert!(memory.inventories_of("py:a").unwrap().is_empty());
    assert_eq!(memory.findings().unwrap(), vec![old.clone()]);
    let key = if failed {
        if empty_reads { None } else { Some(refused.failed_inventories[0].key.as_str()) }
    } else {
        assert_eq!(tests.len(), 1);
        Some(refused.inventory_keys["py:a"].as_str())
    };
    let why = failed.then_some("collection failed");
    crate::save_listing_note::<String>(&store, |_| Some("new-code".into()), "py:a", why, key, |_| {
        Ok(Some(("{}".into(), "new-free".into())))
    }).unwrap();
    assert_eq!(memory.findings().unwrap(), vec![old.clone()]);
    assert!(memory.inventories_of("py:a").unwrap().is_empty());
    assert_eq!(memory.build_reads("unit", "artifact").unwrap(), None);
    assert_eq!(memory.build_writes("unit").unwrap(), None);
    let staged = store.staged.lock().unwrap().clone();
    assert_eq!(staged.len(), 1);
    assert!(!staged[0].id.is_empty());
    assert_eq!(staged[0].source, "py:a");
    assert!(before <= staged[0].started.1 && staged[0].started.1 <= after);
    let listed = (!empty_reads).then(|| Row::new(WT, "a/input", "v1"));
    let reads: Vec<_> = listed.into_iter().chain([Row::new(WT, "a/build-input", "v2")]).collect();
    assert_eq!(staged[0].reads, reads);
    if withdraw {
        memory.withdraw_listing(&staged[0].id).unwrap();
    }
    memory.settle_call().unwrap();
    let inventory = memory.inventories_of("py:a").unwrap();
    if withdraw {
        assert!(inventory.is_empty());
        assert_eq!(memory.findings().unwrap(), vec![old]);
        assert_eq!(memory.build_reads("unit", "artifact").unwrap(), None);
        assert_eq!(memory.build_writes("unit").unwrap(), None);
        return;
    }
    if empty_reads {
        assert!(inventory.is_empty());
        assert_eq!(memory.build_reads("unit", "artifact").unwrap(), None);
        assert_eq!(memory.build_writes("unit").unwrap(), None);
    } else {
        assert_eq!(inventory.len(), 1);
        assert_eq!(inventory[0].rows, vec![Row::new(WT, "a/input", "v1")]);
        assert_eq!(inventory[0].failure.as_deref(), failed.then_some("1:collection failed"));
        if !failed {
            assert_eq!(inventory[0].tests, ["py:a/test_one.py::test_one"]);
        }
        assert_eq!(memory.build_reads("unit", "artifact").unwrap(), Some(vec![Row::new(WT, "a/build-input", "v2")]));
        assert_eq!(memory.build_writes("unit").unwrap(), Some(vec!["target/bin".into()]));
    }
    let notes = crate::kept_listings(&memory).unwrap();
    let newest = crate::notes_for(&notes, "py:a").next().unwrap();
    assert_eq!(newest.code, "new-code");
    assert_eq!(newest.why, why.unwrap_or_default());
    assert_eq!(newest.key.as_deref(), key);
    assert_eq!(newest.roles.is_some(), !failed);
    assert_eq!(newest.free.as_deref(), if failed { None } else { Some("new-free") });
}

macro_rules! note_row {
    ($name:ident, $failed:expr, $empty_reads:expr, $withdraw:expr) => {
        #[test]
        fn $name() { discover_picked_note_row($failed, $empty_reads, $withdraw); }
    };
}

note_row!(discover_picked_note_settles_success, false, false, false);
note_row!(discover_picked_note_settles_kept_failure, true, false, false);
note_row!(discover_picked_note_settles_unkept_failure, true, true, false);
note_row!(discover_picked_note_withdraws_success, false, false, true);
note_row!(discover_picked_note_withdraws_kept_failure, true, false, true);
