// codechi:test zut
use crate::failed_first::FailedFirst;
use cjin_cases::{RunnerConfig, TestCase};
use cjin_runner::{Chain, Discovery, ListingError, RunError, Runner, TestRun, Uncollected};
use std::cell::Cell;
use std::collections::BTreeMap;
use std::path::Path;

struct StandIn(Cell<usize>);

impl Runner for StandIn {
    fn tool_versions(&self, _: &RunnerConfig, _: &Path) -> Option<Vec<(String, String)>> { None }
    fn list(&self, _: &RunnerConfig, _: &str) -> Result<Discovery, ListingError> {
        self.0.set(self.0.get() + 1);
        Ok(Discovery { tests: vec!["inner:test".into()], ..Discovery::default() })
    }
    fn list_naming_unreadable(
        &self, _: &RunnerConfig, _: &str,
    ) -> Result<(Discovery, Vec<Uncollected>), ListingError> {
        self.0.set(self.0.get() + 1);
        Ok((
            Discovery { tests: vec!["inner:test".into()], ..Discovery::default() },
            vec![Uncollected { path: "sample/test_a.py".into(), output: "pytest said".into() }],
        ))
    }
    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> { unreachable!() }
    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> { unreachable!() }
    fn chain(&self, _: &TestCase) -> Chain { Chain::NoChain }
}

#[test]
fn list() {
    for (name, root, failed, calls) in [("rust", "bad", true, 0), ("rust", "good", false, 1), ("other", "bad", false, 1)] {
        let runner = FailedFirst::new(StandIn(Cell::new(0)), BTreeMap::from([(("rust".into(), "bad".into()), "1:cargo metadata failed".into())]));
        let config = RunnerConfig { name: name.into(), kind: "cargo".into(), roots: vec![], program: None };
        match runner.list(&config, root) {
            Err(ListingError::Fatal(text)) if failed => assert_eq!(text, "1:cargo metadata failed", "{name}:{root}"),
            Ok(discovery) if !failed => assert_eq!(discovery.tests, ["inner:test"], "{name}:{root}"),
            _ => panic!("unexpected listing for {name}:{root}"),
        }
        assert_eq!(runner.inner().0.get(), calls, "{name}:{root}");
    }
}

#[test]
fn list_collected() {
    for (name, root, failed, calls) in [("rust", "bad", true, 0), ("rust", "good", false, 1), ("other", "bad", false, 1)] {
        let runner = FailedFirst::new(StandIn(Cell::new(0)), BTreeMap::from([(("rust".into(), "bad".into()), "1:cargo metadata failed".into())]));
        let config = RunnerConfig { name: name.into(), kind: "cargo".into(), roots: vec![], program: None };
        match runner.list_collected(&config, root) {
            Err(ListingError::Fatal(text)) if failed => assert_eq!(text, "1:cargo metadata failed", "{name}:{root}"),
            Ok((discovery, uncollected)) if !failed => {
                assert_eq!(discovery.tests, ["inner:test"], "{name}:{root}");
                assert!(uncollected.is_empty(), "{name}:{root}");
            }
            _ => panic!("unexpected listing for {name}:{root}"),
        }
        assert_eq!(runner.inner().0.get(), calls, "{name}:{root}");
    }
}

#[test]
fn list_naming_unreadable() {
    for (name, root, failed, calls) in [("rust", "bad", true, 0), ("rust", "good", false, 1), ("other", "bad", false, 1)] {
        let runner = FailedFirst::new(StandIn(Cell::new(0)), BTreeMap::from([(("rust".into(), "bad".into()), "1:cargo metadata failed".into())]));
        let config = RunnerConfig { name: name.into(), kind: "cargo".into(), roots: vec![], program: None };
        match runner.list_naming_unreadable(&config, root) {
            Err(ListingError::Fatal(text)) if failed => assert_eq!(text, "1:cargo metadata failed", "{name}:{root}"),
            Ok((discovery, uncollected)) if !failed => {
                assert_eq!(discovery.tests, ["inner:test"], "{name}:{root}");
                let paths: Vec<_> = uncollected.iter().map(|one| one.path.as_str()).collect();
                assert_eq!(paths, ["sample/test_a.py"], "{name}:{root}");
            }
            _ => panic!("unexpected listing for {name}:{root}"),
        }
        assert_eq!(runner.inner().0.get(), calls, "{name}:{root}");
    }
}
