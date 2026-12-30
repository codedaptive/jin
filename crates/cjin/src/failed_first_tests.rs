// codechi:test zut
use crate::failed_first::FailedFirst;
use cjin_cases::{RunnerConfig, TestCase};
use cjin_rows::{Row, WT};
use cjin_runner::{BuildRecords, Chain, Discovery, ListingError, RunError, Runner, TestRun, UncollectedBuild};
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
    fn take_listing_build_records(&self, root: &str) -> BuildRecords {
        assert_eq!(root, "./crates/a");
        self.0.set(self.0.get() + 1);
        listing_records()
    }
    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> { unreachable!() }
    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> { unreachable!() }
    fn chain(&self, _: &TestCase) -> Chain { Chain::NoChain }
    fn uncollected_builds_from(&self, root: &str, source: &str, file: &str) -> UncollectedBuild {
        match (root, source, file) {
            ("crates/a", "src/bin/x.rs", "src/built.rs") => UncollectedBuild::BuiltFrom,
            ("crates/a", "src/bin/x.rs", "src/other.rs") => UncollectedBuild::NotBuiltFrom,
            _ => UncollectedBuild::CannotTell,
        }
    }
}

fn listing_records() -> BuildRecords {
    BuildRecords {
        reads: vec![("build:a".into(), "key".into(), vec![Row::new(WT, "src/lib.rs", "hash")])],
        writes: vec![("build:a".into(), vec!["out/z".into(), "out/a".into()])],
    }
}

#[test]
fn take_listing_build_records() {
    let runner = FailedFirst::new(StandIn(Cell::new(0)), BTreeMap::new());
    assert_eq!(runner.take_listing_build_records("./crates/a"), listing_records());
    assert_eq!(runner.inner().0.get(), 1);
}

#[test]
fn uncollected_builds_from() {
    let runner = FailedFirst::new(StandIn(Cell::new(0)), BTreeMap::new());
    for (root, source, file, want) in [
        ("crates/a", "src/bin/x.rs", "src/built.rs", UncollectedBuild::BuiltFrom),
        ("crates/a", "src/bin/x.rs", "src/other.rs", UncollectedBuild::NotBuiltFrom),
        ("crates/b", "src/bin/x.rs", "src/built.rs", UncollectedBuild::CannotTell),
        ("crates/a", "src/bin/y.rs", "src/built.rs", UncollectedBuild::CannotTell),
    ] {
        assert_eq!(runner.uncollected_builds_from(root, source, file), want, "{root}:{source}:{file}");
    }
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
