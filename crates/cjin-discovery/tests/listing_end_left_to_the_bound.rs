// codechi:test zut
use cjin_cases::{RunnerConfig, TestCase};
use cjin_discovery::discover_all;
use cjin_runner::{Discovery, ListingCall, ListingError, RunError, Runner, TestRun};
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use store_memory::Memory;

struct Fake(Mutex<Vec<(String, Instant)>>);

impl Runner for Fake {
    fn list(&self, call: &ListingCall) -> Result<Discovery, ListingError> {
        self.0.lock().unwrap().push((call.root.into(), call.end));
        if call.root == "a" {
            return Err(ListingError::from(cjin_runner::stopped_text(
                "Listing a", Duration::from_secs(1), true, "listing-timeout",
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
fn the_bound_is_not_folded_into_a_roots_own_end() {
    let build = Duration::from_secs(7200);
    let before = Instant::now();
    cjin_runner::bound_invocation(before + Duration::from_secs(3600));
    let configs = [RunnerConfig { name: "c".into(), kind: "cargo".into(), roots: vec!["a".into(), "b".into()], program: None }];
    let runner = Fake(Mutex::new(Vec::new()));
    let prebuilds = Mutex::new(Vec::new());
    let (_, _, _, refused) = discover_all(
        &configs,
        &BTreeMap::new(),
        &|_| &runner,
        &|roots, end| prebuilds.lock().unwrap().push((roots.to_vec(), end)),
        &|_| "1".into(),
        &|_| "1".into(),
        &Memory::default(),
        build,
    ).unwrap();

    let prebuilds = prebuilds.lock().unwrap();
    assert_eq!(prebuilds.len(), 1);
    assert_eq!(prebuilds[0].0, ["a", "b"]);
    assert!(prebuilds[0].1 >= before + Duration::from_secs(7200));
    let listed = runner.0.lock().unwrap();
    assert_eq!(listed.iter().map(|(root, _)| root.as_str()).collect::<Vec<_>>(), ["a"]);
    assert!(listed[0].1 >= before + Duration::from_secs(7200));
    assert!(refused.faulted.is_empty());
    let (source, text) = refused.stopped.as_ref().unwrap();
    assert_eq!(source, "c:a");
    assert!(text.contains("stopped at the bound"));
    assert!(!text.contains("listing-timeout"));
    assert!(!text.contains("tool fault"));
    assert!(refused.messages.iter().all(|message| !message.contains("build-timeout") && !message.contains("listing-timeout")));
}
