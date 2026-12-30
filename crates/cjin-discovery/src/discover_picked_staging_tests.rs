use crate::MissingStore;
use cjin_cases::{RunnerConfig, TestCase};
use cjin_rows::{Row, WT};
use cjin_runner::{BuildRecords, Chain, Discovery, ListingError, RunError, Runner, StopKind, TestRun};
use cjin_store::{BuildReads, CallKind, CallStart, History, Inventories, RunSettlement};
use std::cell::Cell;
use std::path::Path;
use std::time::{Duration, Instant};
use store_memory::Memory;

pub(crate) struct Listing {
    pub(crate) failed: bool,
    pub(crate) empty_reads: bool,
    pub(crate) listed: Cell<usize>,
    pub(crate) taken: Cell<usize>,
}

impl Runner for Listing {
    fn tool_versions(&self, _: &RunnerConfig, _: &Path) -> Option<Vec<(String, String)>> { None }
    fn list(&self, _: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
        assert_eq!(root, "a");
        self.listed.set(self.listed.get() + 1);
        let rows = if self.empty_reads { vec![] } else { vec![Row::new(WT, "a/input", "v1")] };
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
    let runner = Listing { failed, empty_reads: false, listed: Cell::new(0), taken: Cell::new(0) };
    let configs = [RunnerConfig { name: "py".into(), kind: "pytest".into(), roots: vec!["a".into()], program: None }];
    let (tests, _, _, refused) = crate::discover_picked(
        &configs, &configs, &|_| &runner, &|_| {}, &|_| "v1".into(), &store, &|_| false,
    ).unwrap();
    assert_eq!(runner.listed.get(), usize::from(!stored));
    assert_eq!(runner.taken.get(), usize::from(!stored));
    assert!(store.saved_listings().is_empty());
    if stored {
        assert!(memory.findings().unwrap().is_empty());
        assert!(tests.is_empty());
        assert!(refused.failed.iter().any(|source| source == "py:a"));
        assert_eq!(memory.build_reads("unit", "artifact").unwrap(), None);
        assert_eq!(memory.build_writes("unit").unwrap(), None);
        crate::save_listing_note::<String>(
            &store, |_| Some("code".into()), "py:a", Some("collection failed"), Some("stored"), |_| Ok(None),
        ).unwrap();
        let note = (cjin_store::LISTING_NOTE_KIND.to_owned(), "py:a\tcode\tcollection failed\t\t\tstored".to_owned());
        assert_eq!(memory.findings().unwrap(), vec![note]);
        assert_eq!(runner.taken.get(), 0);
        memory.settle_call().unwrap();
        assert_eq!(memory.build_reads("unit", "artifact").unwrap(), None);
        assert_eq!(memory.build_writes("unit").unwrap(), None);
        return;
    }
    assert!(memory.inventories_of("py:a").unwrap().is_empty());
    assert_eq!(memory.build_reads("unit", "artifact").unwrap(), None);
    assert_eq!(memory.build_writes("unit").unwrap(), None);
    let (why, key) = if failed {
        (Some("collection failed"), refused.failed_inventories[0].key.as_str())
    } else {
        (None, refused.inventory_keys["py:a"].as_str())
    };
    crate::save_listing_note::<String>(&store, |_| Some("code".into()), "py:a", why, Some(key), |_| {
        Ok(Some(("{}".into(), "free".into())))
    }).unwrap();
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

struct Unfinished {
    stop: Option<StopKind>,
    taken: Cell<usize>,
}

impl Runner for Unfinished {
    fn tool_versions(&self, _: &RunnerConfig, _: &Path) -> Option<Vec<(String, String)>> { None }
    fn list(&self, _: &RunnerConfig, _: &str) -> Result<Discovery, ListingError> {
        let own_limit = || cjin_runner::own_limit_fault(
            "Listing a", Duration::from_secs(1), "listing-timeout", Instant::now(),
        );
        Err(ListingError::Pending {
            message: "unfinished".into(), stop: self.stop,
            faults: if self.stop.is_none() { vec![own_limit()] } else { vec![] },
            tracer_reason: None, tests: vec![], unkept: None,
        })
    }
    fn take_listing_build_records(&self, _: &str) -> BuildRecords {
        self.taken.set(self.taken.get() + 1);
        BuildRecords { reads: vec![], writes: vec![] }
    }
    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> { unreachable!() }
    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> { unreachable!() }
    fn chain(&self, _: &TestCase) -> Chain { unreachable!() }
}

#[test]
fn discover_picked_drafts_its_own_listing_timeout_and_no_cut_listing() {
    for (stop, drafted) in [(Some(StopKind::Bound), false), (Some(StopKind::Ended), false), (None, true)] {
        let memory = Memory::default();
        memory.start_call(&CallStart { pid: 123, started_ms: 1000, folder: "/repo".into(), commit: None, kind: CallKind::Prove }).unwrap();
        let store = MissingStore::new(&memory).with_settlement(&memory);
        let runner = Unfinished { stop, taken: Cell::new(0) };
        let configs = [RunnerConfig { name: "py".into(), kind: "pytest".into(), roots: vec!["a".into()], program: None }];
        let save_note = |why: &str| {
            crate::save_listing_note::<String>(&store, |_| Some("code".into()), "py:a", Some(why), None, |_| Ok(None)).unwrap();
        };
        let finding = |why: &str| (cjin_store::LISTING_NOTE_KIND.to_owned(), format!("py:a\tcode\t{why}"));
        if !drafted {
            save_note("earlier");
        }
        let (_, _, _, refused) = crate::discover_picked(
            &configs, &configs, &|_| &runner, &|_| {}, &|_| "v1".into(), &store, &|_| false,
        ).unwrap();
        assert_eq!(runner.taken.get(), usize::from(drafted), "{stop:?}");
        assert_eq!(store.has_listing_draft("py:a"), drafted, "{stop:?}");
        let stopped = refused.stopped.as_ref().map(|(source, _, kind)| (source.as_str(), *kind));
        assert_eq!(stopped, stop.map(|kind| ("py:a", kind)), "{stop:?}");
        if drafted {
            assert!(memory.findings().unwrap().is_empty());
            save_note("unfinished");
        }
        memory.settle_call().unwrap();
        assert!(memory.inventories_of("py:a").unwrap().is_empty(), "{stop:?}");
        let why = if drafted { "unfinished" } else { "earlier" };
        assert_eq!(memory.findings().unwrap(), vec![finding(why)], "{stop:?}");
    }
}
