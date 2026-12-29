// codechi:test rit
#![cfg(unix)]
#[path = "swift/fake.rs"]
mod fake;

use cjin_cases::TestCase;
use cjin_evaluator::Evaluator;
use cjin_execution::Execution;
use cjin_runner::{Ending, RunError, StopKind};
use cjin_runner_swift::Swift;
use cjin_tracer_procio::Procio;
use fake::{config, driver, tree, Answer};
use std::fs;

#[test]
fn prepare_refuses_a_told_stop_before_launching_a_build() {
    let tmp = tempfile::tempdir().unwrap();
    let top = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
    let visible = tree(&top, &[
        ("app/Package.swift", "import PackageDescription\n"),
        ("app/Sources/A/A.swift", "let value = 1\n"),
        ("app/Tests/ATests/T.swift", "import A\n"),
    ]);
    let described = r#"{"dependencies": [], "products": [], "targets": [
        {"c99name": "ATests", "name": "ATests", "path": "Tests/ATests", "sources": ["T.swift"], "target_dependencies": ["A"], "type": "test"},
        {"c99name": "A", "name": "A", "path": "Sources/A", "sources": ["A.swift"], "target_dependencies": [], "type": "library"}]}"#;
    let dumped = r#"{"dependencies": [], "products": [], "targets": [
        {"name": "ATests", "type": "test", "path": null, "exclude": [], "dependencies": [{"byName": ["A", null]}]},
        {"name": "A", "type": "regular", "path": null, "exclude": [], "dependencies": []}]}"#;
    let (program, log) = driver(&top, &[Answer {
        root: "app", described: Some(described.into()), dumped: Some(dumped.into()),
    }], "", "echo \"Test Case '-[ATests.ATests testA]' passed (0.001 seconds).\"\n");
    let (config, jin) = config(&["app"], &program);
    let state = top.join("state");
    let evaluator = Evaluator::new(&top).excluding(state.clone()).set_up().unwrap();
    let ctx = Execution { config: &jin, tracked: &visible, evaluator: &evaluator, state: &state, tracer: &Procio, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
    tracer_fake::settle(&top, Some(state.as_path()));
    let runner = Swift::new(ctx, None);
    let case = TestCase::parse("r:app/Tests/ATests/T.swift::ATests.ATests/testA", &config).unwrap();
    cjin_runner::request_stop();
    let result = runner.prepare(&[(case, vec![])]);
    let calls = if log.exists() { fs::read_to_string(&log).unwrap() } else { String::new() };
    assert!(!calls.lines().any(|line| line.contains(" build ")), "a build was launched after the stop: {calls}");
    assert!(matches!(&result, Err(RunError { ending: Ending::NeverStarted { stop: StopKind::Refused, .. }, faults, .. }) if faults.is_empty()), "{result:?}");
}
