// codechi:test rit
#[path = "swift/fake.rs"]
mod fake;

use cjin_cases::{JinConfig, RunnerConfig};
use cjin_evaluator::Evaluator;
use cjin_execution::Execution;
use cjin_runner::{ListingError, Runner};
use cjin_runner_swift::Swift;
use cjin_tracer_procio::Procio;
use fake::{config, driver, tree, Answer};
use std::fs;
use std::time::{Duration, Instant};

#[test]
fn a_swift_build_stopped_at_the_bound_leaves_the_listing_pending() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let tracked = tree(&top, &[
        ("app/Package.swift", "import PackageDescription\n"),
        ("app/Sources/A/A.swift", "let value = 1\n"),
        ("app/Tests/ATests/T.swift", "import A\n"),
    ]);
    let described = r#"{"dependencies": [], "products": [], "targets": [
        {"c99name": "ATests", "name": "ATests", "path": "Tests/ATests", "sources": ["T.swift"], "target_dependencies": ["A"], "type": "test"},
        {"c99name": "A", "name": "A", "path": "Sources/A", "sources": ["A.swift"], "type": "library"}]}"#;
    let dumped = r#"{"dependencies": [], "products": [], "targets": [
        {"name": "ATests", "type": "test", "path": null, "exclude": [], "dependencies": [{"byName": ["A", null]}]},
        {"name": "A", "type": "regular", "path": null, "exclude": [], "dependencies": []}]}"#;
    let (program, log) = driver(&top, &[Answer {
        root: "app", described: Some(described.into()), dumped: Some(dumped.into()),
    }], "", "");
    fs::write(top.join("fake-swift/build.sh"), "sleep 30\n").unwrap();
    let (config, jin) = config(&["app"], &program);
    let state = top.join("state");
    let evaluator = Evaluator::new(&top).excluding(state.clone());
    let ctx = Execution { config: &jin, tracked: &tracked, evaluator: &evaluator, state: &state, tracer: &Procio, events: None };
    let ting = ting_fake::Fake::default();
    let runner = Swift::new(ctx, Some(&ting), 1);
    cjin_runner::bound_invocation(Instant::now() + Duration::from_secs(10));
    match runner.list(&cjin_runner::ListingCall {
        runner: &config,
        root: "app",
        end: std::time::Instant::now() + std::time::Duration::from_secs(3600),
    }) {
        Err(ListingError::Pending { message, .. }) => {
            assert!(!message.starts_with("4:"), "{message}");
            assert!(message.contains("was stopped at the bound"), "{message}");
            assert!(!message.contains("the Swift build of the tests"), "{message}");
        }
        Err(other) => panic!("expected a pending listing, got {other:?}"),
        Ok(_) => panic!("listing succeeded after the build timed out"),
    }
    let calls = fs::read_to_string(log).unwrap();
    assert!(calls.contains("build --build-tests"), "{calls}");
}
