// codechi:test zut
use crate::{builds_from_once::BuildsFromOnce, Runners};
use cjin_cases::{JinConfig, RunnerConfig, TestCase};
use cjin_runner::{Chain, Discovery, ListingError, RunError, Runner, TestRun};
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Default)]
pub(super) struct StandIn {
    pub first: Option<bool>,
    pub second: Option<bool>,
    pub calls: AtomicUsize,
}

impl Runners for StandIn {
    fn runner(&self, _: &str) -> &dyn Runner { self }
}

impl Runner for StandIn {
    fn tool_versions(&self, _: &RunnerConfig, _: &std::path::Path) -> Option<Vec<(String, String)>> { None }
    fn chain(&self, _: &TestCase) -> Chain { Chain::NoChain }
    fn list(&self, _: &RunnerConfig, _: &str) -> Result<Discovery, ListingError> { unreachable!() }
    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> { unreachable!() }
    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> { unreachable!() }

    fn builds_from(&self, _: &TestCase, file: &str) -> Option<bool> {
        self.calls.fetch_add(1, Ordering::Relaxed);
        if file == "a/data/y.rs" { self.first } else { self.second }
    }
}

#[test]
fn asks_once_per_target_and_file() {
    let runner = RunnerConfig { name: "rs".into(), kind: "cargo".into(), roots: vec![], program: None };
    let config = JinConfig { runners: vec![runner], ..Default::default() };
    let case = |id| TestCase::parse(id, &config.runners[0]).unwrap();
    for (id, file, expected) in [
        ("rs:a/unit/a::two", "a/data/y.rs", 1),
        ("rs:a/bin/a::one", "a/data/y.rs", 2),
        ("rs:a/unit/a::one", "a/data/z.rs", 2),
    ] {
        let runners = StandIn::default();
        let once = BuildsFromOnce::new(&config, &runners);
        once.ask(&case("rs:a/unit/a::one"), "a/data/y.rs");
        once.ask(&case(id), file);
        assert_eq!(runners.calls.load(Ordering::Relaxed), expected, "{id} {file}");
    }
}
