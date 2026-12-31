// codechi:test zut
use crate::case_versions::case_versions;
use crate::Runners;
use cjin_cases::{JinConfig, RunnerConfig, TestCase, TestKind};
use cjin_runner::{Chain, Discovery,ListingError, RunError, Runner, TestRun};
use std::path::Path;

struct Rooted(Option<&'static str>);

impl Runner for Rooted {
    fn tool_versions(&self, _: &RunnerConfig, root: &Path) -> Option<Vec<(String, String)>> {
        Some(vec![("rustc".into(), root.display().to_string())])
    }
    fn root_of(&self, _: &RunnerConfig, _: &TestCase) -> Option<String> {
        self.0.map(String::from)
    }
    fn list(&self, _: &RunnerConfig, _: &str) -> Result<Discovery, ListingError> { unreachable!() }
    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> { unreachable!() }
    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> { unreachable!() }
    fn chain(&self, _: &TestCase) -> Chain { Chain::NoChain }
}

impl Runners for Rooted {
    fn runner(&self, _: &str) -> &dyn Runner { self }
}

#[test]
fn case_versions_keys_the_root_the_store_keeps() {
    let config = JinConfig {
        runners: vec![RunnerConfig { name: "rs".into(), kind: "cargo".into(), roots: vec![], program: None }],
        ..Default::default()
    };
    let rustc = |root: &str| Some(vec![("rustc".to_string(), root.to_string())]);
    for (runner, root, expected) in [
        ("rs", Some("crates/a"), ("crates/a", rustc("crates/a"))),
        ("rs", Some(""), (".", rustc("."))),
        ("zz", Some("crates/a"), (".", None)),
        ("rs", None, (".", None)),
    ] {
        let case = TestCase {
            id: format!("{runner}:crates/a/unit/a::t"),
            runner: runner.into(),
            kind: TestKind::Cargo { root: "crates/a".into(), kind: "unit".into(), target: "a".into(), name: "t".into() },
        };
        assert_eq!(case_versions(&Rooted(root), &config, &case), (expected.0.to_string(), expected.1), "{runner} {root:?}");
    }
}
