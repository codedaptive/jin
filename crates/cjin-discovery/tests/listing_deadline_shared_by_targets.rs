// codechi:test zut
use cjin_cases::{RunnerConfig, TestCase, ToolFault};
use cjin_discovery::discover_all;
use cjin_runner::{Discovery, ListingCall, ListingError, RunError, Runner, TestRun};
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::Duration;
use store_memory::Memory;

struct Fake(Mutex<Vec<String>>);

impl Runner for Fake {
    fn list(&self, call: &ListingCall) -> Result<Discovery, ListingError> {
        self.0.lock().unwrap().push(call.root.into());
        Ok(Discovery { tests: vec![], ignored: vec![], rows: vec![], needs_features: vec![], needs_features_folders: Default::default() })
    }

    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        unreachable!()
    }

    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> {
        Ok(None)
    }
}

#[test]
fn a_root_split_into_targets_shares_one_listing_deadline() {
    let db = Memory::default();
    let configs = [RunnerConfig { name: "py".into(), kind: "pytest".into(), roots: vec!["t/a.py".into(), "t/b.py".into(), "t/c.py".into(), "u".into()], program: None }];
    let listings = BTreeMap::from([
        ("py:t/a.py".into(), "py:t".into()),
        ("py:t/b.py".into(), "py:t".into()),
        ("py:t/c.py".into(), "py:t".into()),
    ]);
    let runner = Fake(Mutex::new(Vec::new()));
    let result = discover_all(
        &configs,
        &listings,
        &|_| &runner,
        &|_, _| {},
        &|_| "1".into(),
        &|_| "1".into(),
        &db,
        Duration::ZERO,
    );
    assert!(result.is_ok(), "expected discovery to preserve the later root, got {result:?}");
    let (_, _, _, refused) = result.unwrap();
    assert_eq!(*runner.0.lock().unwrap(), ["t/a.py", "u"]);
    assert_eq!(refused.failed, ["py:t/b.py", "py:t/c.py"]);
    assert_eq!(refused.faulted.iter().map(|(source, _)| source.as_str()).collect::<Vec<_>>(), ["py:t/b.py", "py:t/c.py"]);
    for (source, message) in &refused.faulted {
        assert!(message.contains("py:t listing"), "{source}: {message}");
        assert_eq!(ToolFault::from_text(message).expect(message).reason, "listing-timeout");
    }
    assert!(refused.stopped.is_none());
}
