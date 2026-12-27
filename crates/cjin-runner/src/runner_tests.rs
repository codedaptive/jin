// codechi:test zut
use super::*;

struct StandIn;

impl Runner for StandIn {
    fn tool_versions(&self, _: &RunnerConfig, _: &Path) -> Option<Vec<(String, String)>> { None }
    fn list(&self, _: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
        match root {
            "good" => Ok(Discovery { tests: vec!["r:good/test_a.py::test_one".into()], ..Default::default() }),
            _ => Err(ListingError::Fatal("x".into())),
        }
    }
    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> { unreachable!() }
    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> { unreachable!() }
    fn chain(&self, _: &TestCase) -> Chain { Chain::NoChain }
}

#[test]
fn root_of() {
    for (kind, id, expected) in [
        ("cargo", "r:crates/a/unit/a::check", Some("crates/a")),
        ("cargo", "r:/unit/a::check", Some(".")),
        ("pytest", "r:sample/test_a.py::test_one", None),
        ("swift", "r:Tests/A.swift::A.check()", None),
    ] {
        let config = RunnerConfig { name: "r".into(), kind: kind.into(), roots: vec![], program: None };
        let case = TestCase::parse(id, &config).unwrap();
        assert_eq!(StandIn.root_of(&config, &case).as_deref(), expected, "{id}");
    }
}

#[test]
fn list_naming_unreadable() {
    let config = RunnerConfig { name: "r".into(), kind: "pytest".into(), roots: vec![], program: None };
    for (root, expected) in [
        ("good", Ok((vec!["r:good/test_a.py::test_one".to_string()], vec![]))),
        ("bad", Err(ListingError::Fatal("x".into()))),
    ] {
        let actual = StandIn.list_naming_unreadable(&config, root)
            .map(|(discovery, uncollected)| (discovery.tests, uncollected));
        assert_eq!(actual, expected, "{root}");
    }
}
