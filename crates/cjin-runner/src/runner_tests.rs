// codechi:test zut
use super::*;

struct StandIn;

impl Runner for StandIn {
    fn tool_versions(&self, _: &RunnerConfig, _: &Path) -> Option<Vec<(String, String)>> { None }
    fn list(&self, _: &RunnerConfig, _: &str) -> Result<Discovery, ListingError> { unreachable!() }
    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> { unreachable!() }
    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> { unreachable!() }
    fn chain(&self, _: &TestCase) -> Chain { Chain::NoChain }
}

#[test]
fn take_listing_build_records() {
    assert_eq!(StandIn.take_listing_build_records("root"), crate::BuildRecords { reads: vec![], writes: vec![] });
}

#[test]
fn uncollected_builds_from() {
    assert_eq!(StandIn.uncollected_builds_from("root", "root/test.rs", "root/src.rs"), crate::UncollectedBuild::Alone);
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
