// codechi:test zit
use cjin_cases::{RunnerConfig, TestCase};
use cjin_discovery::{discover_picked, MissingStore};
use cjin_runner::{Chain, Discovery, ListingError, RunError, Runner, TestRun};
use std::path::Path;
use store_memory::Memory;

struct Fake;

impl Runner for Fake {
    fn list(&self, _: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
        Err(ListingError::Fatal(match root {
            "a" => "a is a root of runner s, but holds no Package.swift.",
            "b" => "1:b does not compile\nerror[E0425]: cannot find value `x`",
            _ => unreachable!(),
        }.into()))
    }
    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> { unreachable!() }
    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> { Ok(None) }
    fn chain(&self, _: &TestCase) -> Chain { Chain::NoChain }
    fn tool_versions(&self, _: &RunnerConfig, _: &Path) -> Option<Vec<(String, String)>> { None }
}

#[test]
fn listing_first_stop_is_kept_in_root_order() {
    let swift = RunnerConfig { name: "s".into(), kind: "swift".into(), roots: vec!["a".into()], program: None };
    let cargo = RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["b".into()], program: None };
    let swift_message = "s:a: a is a root of runner s, but holds no Package.swift.";
    let cargo_message = "r:b: 1:b does not compile\nerror[E0425]: cannot find value `x`";
    for (configs, fatal, failed, messages) in [
        ([swift.clone(), cargo.clone()], "1:a is a root of runner s, but holds no Package.swift.", ["s:a", "r:b"], [swift_message, cargo_message]),
        ([cargo, swift], "1:b does not compile\nerror[E0425]: cannot find value `x`", ["r:b", "s:a"], [cargo_message, swift_message]),
    ] {
        let (_, _, _, refused) = discover_picked(
            &configs, &configs, &|_| &Fake, &|_| {}, &|_| "fixed".into(), &MissingStore::new(&Memory::default()), &|_| false,
        ).unwrap();
        assert_eq!(refused.fatal.as_deref(), Some(fatal));
        assert!(refused.faulted.is_empty());
        assert_eq!(refused.messages, messages);
        assert_eq!(refused.failed, failed);
    }
}
