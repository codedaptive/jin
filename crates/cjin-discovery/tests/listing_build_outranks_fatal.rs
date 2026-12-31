// codechi:test zut
use cjin_cases::{RunnerConfig, TestCase};
use cjin_discovery::discover_all;
use cjin_runner::{Discovery, ListingCall, ListingError, RunError, Runner, TestRun};
use store_memory::Memory;

struct Fake;

impl Runner for Fake {
    fn list(&self, call: &ListingCall) -> Result<Discovery, ListingError> {
        let error = match call.root {
            "a" => "a is a root of runner s, but holds no Package.swift.",
            "b" => "1:b does not compile\nerror[E0425]: cannot find value `x`",
            _ => unreachable!(),
        };
        Err(ListingError::Fatal(error.into()))
    }

    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        unreachable!()
    }

    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> {
        Ok(None)
    }
}

#[test]
fn listing_build_outranks_fatal() {
    let swift = RunnerConfig { name: "s".into(), kind: "swift".into(), roots: vec!["a".into()], program: None };
    let cargo = RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["b".into()], program: None };
    for (configs, failed) in [
        ([swift.clone(), cargo.clone()], ["s:a", "r:b"]),
        ([cargo, swift], ["r:b", "s:a"]),
    ] {
        let (_, _, _, refused) = discover_all(&configs, &Default::default(), &|_| &Fake, &|_, _| {}, &|_| "fixed".into(), &|_| "fixed".into(), &Memory::default(), std::time::Duration::from_secs(360)).unwrap();
        assert_eq!(refused.fatal.as_deref(), Some("1:b does not compile\nerror[E0425]: cannot find value `x`"), "{failed:?}");
        assert_eq!(refused.faulted, [(
            "s:a".into(),
            "a is a root of runner s, but holds no Package.swift.\ntool fault: internal; slower path: the tests run by their own tool, without Jin".into(),
        )], "{failed:?}");
        assert_eq!(refused.messages, ["r:b: 1:b does not compile\nerror[E0425]: cannot find value `x`"], "{failed:?}");
        assert_eq!(refused.failed, failed);
    }
}
