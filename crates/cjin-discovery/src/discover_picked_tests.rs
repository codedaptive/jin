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
        &configs, &|_| &runner, &|_| {}, &|_| "1".into(), &MissingStore::new(&db), &|_| true,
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
