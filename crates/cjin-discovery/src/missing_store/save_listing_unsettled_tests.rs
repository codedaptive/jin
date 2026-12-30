use super::MissingStore;
use cjin_rows::{Row, WT};
use cjin_runner::BuildRecords;
use cjin_store::{BuildReads, CallKind, CallStart, History, Inventories, RunSettlement, StagedRun, UnsettledListing, UnsettledListingOutcome, UnsettledRun};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, UNIX_EPOCH};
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
    let outcome = UnsettledListingOutcome::Listed { tests: &tests, ignored: &ignored, needs_features: None, test_files: &files };
    store.save_listing_unsettled("cargo:a", "key", &rows, outcome, UNIX_EPOCH + Duration::from_secs(100), &builds).unwrap();
    let staged = store.staged.lock().unwrap().clone();
    assert_eq!(staged.len(), 1);
    assert!(!staged[0].is_empty());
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
    assert_eq!(memory.build_reads("unit", "artifact").unwrap(), Some(vec![Row::new(WT, "src/lib.rs", "v2")]));
    assert_eq!(memory.build_writes("unit").unwrap(), Some(vec!["target/bin".into()]));
}

#[test]
fn save_listing_unsettled_latches_failure_and_suppresses_later_writes() {
    let memory = Memory::default();
    let failure = FailingSettlement(AtomicUsize::new(0));
    let store = MissingStore::new(&memory).with_settlement(&failure);
    let outcome = UnsettledListingOutcome::Failed { failure: "listing failed" };
    let builds = BuildRecords::default();
    for key in ["first", "second"] {
        store.save_listing_unsettled("cargo:a", key, &[], outcome, UNIX_EPOCH, &builds).unwrap();
    }
    assert_eq!(failure.0.load(Ordering::SeqCst), 1);
    assert!(store.unusable());
    assert_eq!(store.unusable_reason().as_deref(), Some("disk full"));
    assert!(store.staged.lock().unwrap().is_empty());
    assert!(store.saved_listings().is_empty());
    store.save_inventory_needing("cargo:b", "key", &[], &[], &[], None, &[]).unwrap();
    assert!(memory.inventories_of("cargo:b").unwrap().is_empty());
}
