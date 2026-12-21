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
fn swift_listing_stops_at_the_root_end() {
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
    fs::write(top.join("fake-swift/list.sh"), "sleep 30\n").unwrap();
    let (config, jin) = config(&["app"], &program);
    let state = top.join("state");
    let evaluator = Evaluator::new(&top).excluding(state.clone());
    let ctx = Execution { config: &jin, tracked: &tracked, evaluator: &evaluator, state: &state, tracer: &Procio, events: None };
    let ting = ting_fake::Fake::default();
    let runner = Swift::new(ctx, Some(&ting), 1);
    let started = Instant::now();
    let error = runner.list(&cjin_runner::ListingCall {
        runner: &config, root: "app", end: started + Duration::from_secs(2),
    }).err().unwrap();
    assert!(started.elapsed() < Duration::from_secs(10));
    assert!(fs::read_to_string(log).unwrap().contains("test list"));
    let ListingError::Fatal(message) = error else { panic!("expected fatal listing timeout, got {error:?}") };
    assert!(message.starts_with("4:"), "{message}");
    assert!(message.contains("tool fault: listing-timeout"), "{message}");
    assert!(!cjin_runner::at_bound(&message), "{message}");
}
