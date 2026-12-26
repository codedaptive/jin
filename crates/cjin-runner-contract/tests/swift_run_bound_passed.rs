// codechi:test rit
#![cfg(unix)]
#[path = "swift/fake.rs"]
mod fake;

use cjin_cases::TestCase;
use cjin_evaluator::Evaluator;
use cjin_execution::Execution;
use cjin_runner::{RunError, Runner, StopKind};
use cjin_runner_swift::Swift;
use cjin_tracer_procio::Procio;
use fake::{config, driver, tree, Answer};
use std::fs;
use std::time::{Duration, Instant};

#[test]
fn a_swift_run_after_the_bound_has_passed_launches_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let visible = tree(&top, &[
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
    }], "", "echo \"Test Case '-[ATests.ATests testA]' passed (0.001 seconds).\"\n");
    let (config, jin) = config(&["app"], &program);
    let state = top.join("state");
    let evaluator = Evaluator::new(&top).excluding(state.clone()).set_up().unwrap();
    let ctx = Execution { config: &jin, tracked: &visible, evaluator: &evaluator, state: &state, tracer: &Procio, tools: None, events: None };
    tracer_fake::settle(&top, Some(state.as_path()));
    let runner = Swift::new(ctx, None);
    let [a, b] = ["testA", "testB"].map(|name| {
        TestCase::parse(&format!("r:app/Tests/ATests/T.swift::ATests.ATests/{name}"), &config).unwrap()
    });
    let first = runner.run(&a).unwrap();
    assert_eq!(first.outcome, "pass", "{first:?}");
    let before = fs::read_to_string(&log).unwrap();
    assert_eq!(before.lines().filter(|line| line.contains(" test --skip-build ")).count(), 1, "{before}");
    fs::remove_file(&program).unwrap();
    cjin_runner::bound_invocation(Instant::now());
    for label in ["the bound passed", "the bound passed, then a stop was told"] {
        if label.ends_with("told") {
            cjin_runner::request_stop();
        }
        let bounded = runner.run_file(&[&a, &b]);
        assert_eq!(fs::read_to_string(&log).unwrap(), before, "{label}: a program was launched after the bound");
        match bounded {
            Err(RunError::Bounded { message, stop: StopKind::Bound, kept, .. }) => {
                assert_eq!(message, cjin_runner::stopped_at_bound(&a.id, Duration::ZERO), "{label}");
                assert_eq!(kept.len(), 2, "{label}");
                assert!(kept.iter().all(Option::is_none), "{label}: {kept:?}");
            }
            other => panic!("{label}: expected a stop at the bound, got {other:?}"),
        }
    }
}
