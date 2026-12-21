// codechi:test zit
use cjin_cases::{JinConfig, RunnerConfig};
use cjin_evaluator::Evaluator;
use cjin_execution::Execution;
use cjin_runner::{ListingCall, ListingError, Runner};
use cjin_runner_cargo::Cargo;
use cjin_tracer::Traced;
use std::collections::BTreeSet;
use std::time::{Duration, Instant};
use store_memory::Memory;
use tracer_fake::Fake;

#[test]
fn prebuild_cargo_observes_the_root_deadline() {
    for (label, seconds, expected_calls) in [("near", 20, 1), ("over_limit", 3600, 1), ("expired", 0, 0)] {
        let tmp = tempfile::tempdir().unwrap();
        let top = tmp.path().canonicalize().unwrap();
        let root = top.join("sample");
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::write(root.join("Cargo.toml"), "[package]\nname='sample'\nversion='0.1.0'\nedition='2021'\n[workspace]\n").unwrap();
        std::fs::write(root.join("src/lib.rs"), "pub fn sample() {}\n").unwrap();
        let state = top.join("state");
        let evaluator = Evaluator::new(&top).excluding(state.clone());
        let config = JinConfig {
            runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["sample".into()], program: None }],
            ..Default::default()
        };
        let tracer = Fake::new([Traced { code: None, over_limit: true, ..Default::default() }]);
        let tracked = BTreeSet::new();
        let ctx = Execution { config: &config, evaluator: &evaluator, state: &state, tracer: &tracer, tracked: &tracked, events: None };
        let store = Memory::default();
        let runner = Cargo::new(ctx).with_build_reads(&store);
        runner.workspace_meta("sample", None).unwrap();
        runner.prebuild_cargo(&["sample".into()], Instant::now() + Duration::from_secs(seconds));
        let error = runner.list(&ListingCall {
            runner: &config.runners[0], root: "sample", end: Instant::now() + Duration::from_secs(3600),
        }).err().expect("prebuild should fail");
        let ListingError::Fatal(message) = error else { panic!("{label}: expected Fatal, got {error:?}") };
        assert!(message.starts_with("4:"), "{label}: {message}");
        assert!(message.contains("build-timeout"), "{label}: {message}");
        assert!(!cjin_runner::at_bound(&message), "{label}: {message}");
        let calls = tracer.calls.lock().unwrap();
        assert_eq!(calls.len(), expected_calls, "{label}");
        if label == "near" {
            assert!(calls[0].limit > Duration::from_secs(15), "{label}: {:?}", calls[0].limit);
            assert!(calls[0].limit <= Duration::from_secs(20), "{label}: {:?}", calls[0].limit);
        }
    }
}
