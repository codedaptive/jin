// codechi:test zut
use cjin_cases::{RunnerConfig, TestCase, ToolFault};
use cjin_discovery::discover_all;
use cjin_runner::{Discovery, ListingCall, ListingError, RunError, Runner, TestRun};
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use store_memory::Memory;

struct Fake {
    listed: Mutex<Vec<(String, Instant)>>,
    build: Duration,
}

impl Runner for Fake {
    fn list(&self, call: &ListingCall) -> Result<Discovery, ListingError> {
        self.listed.lock().unwrap().push((call.root.into(), call.end));
        if call.root == "a" {
            return Err(ListingError::Fatal(cjin_runner::stopped_text(
                "the Cargo build", self.build, false, "build-timeout",
            )));
        }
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
fn a_prebuild_gets_its_own_end_and_a_build_timeout_faults_only_its_root() {
    let db = Memory::default();
    let configs = [RunnerConfig { name: "c".into(), kind: "cargo".into(), roots: vec!["a".into(), "b".into()], program: None }];
    let build = Duration::from_secs(50);
    let runner = Fake { listed: Mutex::new(Vec::new()), build };
    let prebuilds = Mutex::new(Vec::new());
    let before = Instant::now();
    let result = discover_all(
        &configs,
        &BTreeMap::new(),
        &|_| &runner,
        &|roots, end| {
            assert!(runner.listed.lock().unwrap().is_empty());
            prebuilds.lock().unwrap().push((roots.to_vec(), end));
        },
        &|_| "1".into(),
        &|_| "1".into(),
        &db,
        build,
    );
    let after = Instant::now();
    let (_, _, _, refused) = result.unwrap();
    let prebuilds = prebuilds.lock().unwrap();
    assert_eq!(prebuilds.len(), 1);
    assert_eq!(prebuilds[0].0, ["a", "b"]);
    assert!(before + build <= prebuilds[0].1 && prebuilds[0].1 <= after + build);
    let listed = runner.listed.lock().unwrap();
    assert_eq!(listed.iter().map(|(root, _)| root.as_str()).collect::<Vec<_>>(), ["a", "b"]);
    assert!(before + build <= listed[1].1 && listed[1].1 <= after + build);
    assert_eq!(refused.faulted.iter().map(|(source, _)| source.as_str()).collect::<Vec<_>>(), ["c:a"]);
    assert_eq!(ToolFault::from_text(&refused.faulted[0].1).unwrap().reason, "build-timeout");
    assert_eq!(refused.failed, ["c:a"]);
    assert!(refused.stopped.is_none());
}
