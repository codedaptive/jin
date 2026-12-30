use crate::MissingStore;
use cjin_cases::{RunnerConfig, TestCase};
use cjin_rows::{Row, WT};
use cjin_runner::{BuildRecords, Chain, Discovery, ListingError, RunError, Runner, TestRun};
use cjin_store::{BuildReads, CallKind, CallStart, History, Inventories, RunSettlement};
use std::cell::Cell;
use std::path::Path;
use store_memory::Memory;

struct Listing {
    failed: bool,
    listed: Cell<usize>,
    taken: Cell<usize>,
}

impl Runner for Listing {
    fn tool_versions(&self, _: &RunnerConfig, _: &Path) -> Option<Vec<(String, String)>> { None }
    fn list(&self, _: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
        assert_eq!(root, "a");
        self.listed.set(self.listed.get() + 1);
        let rows = vec![Row::new(WT, "a/input", "v1")];
        if self.failed {
            Err(ListingError::Failed { message: "1:collection failed".into(), reads: rows })
        } else {
            Ok(Discovery { tests: vec!["py:a/test_one.py::test_one".into()], rows, ..Discovery::default() })
        }
    }
    fn take_listing_build_records(&self, root: &str) -> BuildRecords {
        assert_eq!(root, "a");
        self.taken.set(self.taken.get() + 1);
        BuildRecords {
            reads: vec![("unit".into(), "artifact".into(), vec![Row::new(WT, "a/build-input", "v2")])],
            writes: vec![("unit".into(), vec!["target/bin".into()])],
        }
    }
    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> { unreachable!() }
    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> { unreachable!() }
    fn chain(&self, _: &TestCase) -> Chain { unreachable!() }
}

fn staging_row(failed: bool, stored: bool) {
    let memory = Memory::default();
    let rows = vec![Row::new(WT, "a/input", "v1")];
    if stored {
        memory.save_failed_inventory("py:a", "stored", &rows, "1:collection failed").unwrap();
    }
    memory.start_call(&CallStart { pid: 123, started_ms: 1000, folder: "/repo".into(), commit: None, kind: CallKind::Prove }).unwrap();
    let store = MissingStore::new(&memory).with_settlement(&memory);
    let runner = Listing { failed, listed: Cell::new(0), taken: Cell::new(0) };
    let configs = [RunnerConfig { name: "py".into(), kind: "pytest".into(), roots: vec!["a".into()], program: None }];
    let (tests, _, _, refused) = crate::discover_picked(
        &configs, &|_| &runner, &|_| {}, &|_| "v1".into(), &store, &|_| false,
    ).unwrap();
    assert_eq!(runner.listed.get(), usize::from(!stored));
    assert_eq!(runner.taken.get(), usize::from(!stored));
    assert!(store.saved_listings().is_empty());
    if stored {
        assert!(tests.is_empty());
        assert!(refused.failed.iter().any(|source| source == "py:a"));
        assert_eq!(memory.build_reads("unit", "artifact").unwrap(), None);
        assert_eq!(memory.build_writes("unit").unwrap(), None);
        return;
    }
    assert!(memory.inventories_of("py:a").unwrap().is_empty());
    assert_eq!(memory.build_reads("unit", "artifact").unwrap(), None);
    assert_eq!(memory.build_writes("unit").unwrap(), None);
    memory.settle_call().unwrap();
    let inventory = memory.inventories_of("py:a").unwrap();
    assert_eq!(inventory.len(), 1);
    assert_eq!(inventory[0].rows, rows);
    if failed {
        assert!(tests.is_empty());
        assert_eq!(inventory[0].failure.as_deref(), Some("1:collection failed"));
    } else {
        assert_eq!(tests.iter().map(|test| test.id.as_str()).collect::<Vec<_>>(), ["py:a/test_one.py::test_one"]);
        assert_eq!(inventory[0].tests, ["py:a/test_one.py::test_one"]);
        assert_eq!(inventory[0].failure, None);
    }
    assert_eq!(memory.build_reads("unit", "artifact").unwrap(), Some(vec![Row::new(WT, "a/build-input", "v2")]));
    assert_eq!(memory.build_writes("unit").unwrap(), Some(vec!["target/bin".into()]));
}

macro_rules! row {
    ($name:ident, $failed:expr, $stored:expr) => {
        #[test]
        fn $name() { staging_row($failed, $stored); }
    };
}

row!(discover_picked_stages_success_builds, false, false);
row!(discover_picked_stages_failed_builds, true, false);
row!(discover_picked_does_not_take_stored_failure_builds, true, true);
