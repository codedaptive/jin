// codechi:test zit
use cjin_cases::{RunnerConfig, TestCase};
use cjin_discovery::{discover_picked, FailedInventory, MissingStore};
use cjin_rows::{Row, WT};
use cjin_runner::{Chain, Discovery, ListingError, RunError, Runner, TestRun};
use cjin_store::Inventories;
use std::cell::Cell;
use std::path::Path;
use store_memory::Memory;

struct Listing<'a> {
    mode: &'a str,
    calls: Cell<usize>,
}

impl Runner for Listing<'_> {
    fn tool_versions(&self, _: &RunnerConfig, _: &Path) -> Option<Vec<(String, String)>> { None }
    fn list(&self, _: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
        self.calls.set(self.calls.get() + 1);
        assert_eq!(root, "a");
        match self.mode {
            "failed" => Err(ListingError::Failed {
                message: "1:collection failed".into(), reads: vec![Row::new(WT, "a/x.py", "1")],
            }),
            "fresh" => Ok(Discovery {
                tests: vec!["py:a/test_one.py::test_one".into()],
                rows: vec![Row::new(WT, "a/x.py", "2")],
                ..Discovery::default()
            }),
            _ => { assert_ne!(self.mode, "never", "listed again"); unreachable!() },
        }
    }
    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> { unreachable!() }
    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> { unreachable!() }
    fn chain(&self, _: &TestCase) -> Chain { unreachable!() }
}

#[test]
fn failed_listing_answers_only_while_its_reads_match() {
    let mut failures = Vec::new();
    for (row, name, kind, source, current, expected_test, failure, both) in [
        ("pytest matching", "py", "pytest", "py:a", "1", None, "collection failed", false),
        ("pytest changed", "py", "pytest", "py:a", "2", Some("py:a/test_one.py::test_one"), "collection failed", false),
        ("cargo matching", "rs", "cargo", "rs:a", "1", None, "build failed", false),
        ("both match, ok first", "py", "pytest", "py:a", "1", None, "collection failed", true),
    ] {
        if std::panic::catch_unwind(|| {
            let db = Memory::default();
            let configs = [RunnerConfig { name: name.into(), kind: kind.into(), roots: vec!["a".into()], program: None }];
            if both {
                db.save_inventory_needing("py:a", "a", &[Row::new(WT, "a/x.py", "1"), Row::new(WT, "a/y.py", "1")],
                    &["py:a/test_one.py::test_one".into()], &[], None,
                    &[("py:a/test_one.py::test_one".into(), "a/test_one.py".into())]).unwrap();
                db.save_failed_inventory("py:a", "b", &[Row::new(WT, "a/x.py", "1")], "1:collection failed").unwrap();
            } else if kind == "pytest" {
                let first = Listing { mode: "failed", calls: Cell::new(0) };
                let (_, _, _, refused) = discover_picked(
                    &configs, &configs, &|_| &first, &|_| {}, &|_| "1".into(), &MissingStore::new(&db), &|_| false,
                ).unwrap();
                assert_eq!(first.calls.get(), 1, "{row}");
                assert!(refused.failed.iter().any(|source| source == "py:a"), "{row}: {refused:?}");
                let rows = vec![Row::new(WT, "a/x.py", "1")];
                assert_eq!(refused.failed_inventories, vec![FailedInventory {
                    source: "py:a".into(), key: cjin_rows::registration_key(&rows), rows,
                    failure: "1:collection failed".into(),
                }], "{row}");
            } else {
                db.save_failed_inventory("rs:a", "k", &[Row::new(WT, "a/lib.rs", "1")], "1:build failed").unwrap();
            }
            let second = Listing { mode: if expected_test.is_some() { "fresh" } else { "never" }, calls: Cell::new(0) };
            let (tests, _, _, refused) = discover_picked(
                &configs, &configs, &|_| &second, &|roots| assert!(!roots.iter().any(|root| root == "a"), "{row}"),
                &|_| current.into(), &MissingStore::new(&db), &|_| false,
            ).unwrap();
            assert!(refused.failed_inventories.is_empty(), "{row}: {refused:?}");
            if let Some(id) = expected_test {
                assert_eq!(second.calls.get(), 1, "{row}");
                assert_eq!(tests.iter().map(|test| test.id.as_str()).collect::<Vec<_>>(), [id], "{row}");
            } else {
                assert_eq!(second.calls.get(), 0, "{row}");
                assert!(tests.is_empty(), "{row}: {tests:?}");
                assert!(refused.failed.iter().any(|failed| failed == source), "{row}: {refused:?}");
                assert!(refused.fatal.iter().chain(&refused.messages).any(|text| text.contains(failure)), "{row}: {refused:?}");
            }
        }).is_err() {
            failures.push(row);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
