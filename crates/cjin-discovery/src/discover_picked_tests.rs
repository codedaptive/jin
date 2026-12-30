// codechi:test zut
use crate::{discover_picked, MissingStore};
use cjin_cases::{RunnerConfig, TestCase};
use cjin_runner::{Chain, Discovery, ListingError, RunError, RunFault, Runner, StopKind, TestRun};
use cjin_store::Inventories;
use std::path::Path;
use store_memory::Memory;

struct Listing {
    second: Result<String, RunFault>,
}

impl Runner for Listing {
    fn tool_versions(&self, _: &RunnerConfig, _: &Path) -> Option<Vec<(String, String)>> { None }

    fn list(&self, _: &RunnerConfig, _: &str) -> Result<Discovery, ListingError> {
        Ok(Discovery {
            tests: vec!["py:a/good.py::test_good".into(), "py:a/other.py::test_other".into()],
            ..Discovery::default()
        })
    }

    fn file_of(&self, case: &TestCase) -> Result<String, RunFault> {
        if case.id == "py:a/good.py::test_good" {
            Ok("a/owned/".into())
        } else {
            self.second.clone()
        }
    }

    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> { unreachable!() }
    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> { unreachable!() }
    fn chain(&self, _: &TestCase) -> Chain { unreachable!() }
}

fn discover_picked_row(second: Result<String, RunFault>) {
    let db = Memory::default();
    let runner = Listing { second: second.clone() };
    let configs = [RunnerConfig {
        name: "py".into(), kind: "pytest".into(), roots: vec!["a".into()], program: None,
    }];
    let (tests, relisted, _, refused) = discover_picked(
        &configs, &configs, &|_| &runner, &|_| {}, &|_| "1".into(), &MissingStore::new(&db), &|_| true,
    ).unwrap();
    let inventories = db.inventories_of("py:a").unwrap();
    match second {
        Err(RunFault::Failed(_)) => {
            assert!(tests.is_empty());
            assert!(relisted.is_empty());
            assert!(inventories.is_empty());
            assert!(refused.pending.is_empty());
            assert!(refused.unkept.is_empty());
            assert!(refused.seen.is_empty());
            assert!(refused.failed.iter().any(|source| source == "py:a"));
            let fault = refused.faulted.iter().find(|(source, _)| source == "py:a").unwrap();
            assert!(fault.1.contains("listing-incomplete"));
            assert!(fault.1.contains("py:a/other.py::test_other"));
            assert!(fault.1.contains("lookup broke"));
        }
        Err(RunFault::Stopped(StopKind::PassedOver, _)) => {
            assert!(tests.is_empty());
            assert!(relisted.is_empty());
            assert!(inventories.is_empty());
            assert_eq!(refused.stopped, None);
            assert!(refused.failed.iter().any(|source| source == "py:a"));
        }
        Err(RunFault::Stopped(kind, text)) => {
            assert!(tests.is_empty());
            assert!(relisted.is_empty());
            assert!(inventories.is_empty());
            assert_eq!(refused.stopped, Some(("py:a".into(), text, kind)));
        }
        Ok(_) => {
            assert_eq!(tests.iter().map(|case| case.id.as_str()).collect::<Vec<_>>(),
                ["py:a/good.py::test_good", "py:a/other.py::test_other"]);
            assert_eq!(relisted, ["py:a"]);
            assert_eq!(inventories.len(), 1);
            assert_eq!(inventories[0].test_files, [
                ("py:a/good.py::test_good".into(), "a/owned/".into()),
                ("py:a/other.py::test_other".into(), "a/resolved.py".into()),
            ]);
        }
    }
}

macro_rules! row {
    ($name:ident, $second:expr) => {
        #[test]
        fn $name() { discover_picked_row($second); }
    };
}

row!(discover_picked_failed_file, Err(RunFault::Failed("lookup broke".into())));
row!(discover_picked_stopped_file, Err(RunFault::Stopped(StopKind::Ended, "stop marker".into())));
row!(discover_picked_passed_over_file, Err(RunFault::Stopped(StopKind::PassedOver, "passed marker".into())));
row!(discover_picked_runner_files, Ok("a/resolved.py".into()));

#[test]
fn discover_picked_refuses_a_walk_runner_that_is_not_configured() {
    let db = Memory::default();
    let runner = runner_fake::Fake::default();
    let walk = [RunnerConfig { name: "walked".into(), kind: "pytest".into(), roots: vec!["a".into()], program: None }];
    let configured = [RunnerConfig { name: "other".into(), ..walk[0].clone() }];
    let error = discover_picked(
        &walk, &configured, &|_| &runner, &|_| {}, &|_| "1".into(), &MissingStore::new(&db), &|_| true,
    ).unwrap_err();
    assert!(error.contains("walked"), "{error}");
}

#[test]
fn discover_picked_cached_failure_uses_configured_root() {
    use cjin_rows::{Row, ABSENT, WT};
    use cjin_store::{Observations, SavedRun};

    let test = "py:a/sub/test_x.py::test_x";
    let rows = [Row::new(WT, "a/src.py", "old")];
    let db = Memory::default();
    db.save_inventory_needing("py:a/sub", "listed", &rows, &[test.into()], &[], None,
        &[(test.into(), "a/sub/test_x.py".into())]).unwrap();
    db.save_run(&SavedRun {
        test, key: "run", rows: &rows, duration_ms: Some(1), platform: "p", outcome: "pass",
        output: "", caller: "test", group: None, reason: None,
    }, &[]).unwrap();
    db.save_failed_inventory("py:a/sub/test_x.py", "failed", &[Row::new(WT, "cache", "same")], "1:build failed").unwrap();
    let walk = [RunnerConfig { name: "py".into(), kind: "pytest".into(), roots: vec!["a/sub/test_x.py".into()], program: None }];
    let configured = [RunnerConfig { name: "py".into(), kind: "pytest".into(), roots: vec!["a".into(), "a/sub".into()], program: None }];
    let runner = runner_fake::Fake::default();
    let (_, relisted, _, refused) = discover_picked(
        &walk, &configured, &|_| &runner, &|_| {}, &|row| if row.name == "cache" { "same".into() } else { ABSENT.into() },
        &MissingStore::new(&db), &|_| true,
    ).unwrap();
    assert!(relisted.is_empty());
    assert_eq!(refused.failed, ["py:a/sub/test_x.py"]);
    assert_eq!(refused.fatal.as_deref(), Some(
        "1:py:a/sub/test_x.py::test_x tests a/src.py, which no longer exists. Delete the test or point it at the new file.\nbuild failed"
    ));
}
