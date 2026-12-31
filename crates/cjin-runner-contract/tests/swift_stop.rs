// codechi:test rit
#![cfg(unix)]
#[path = "swift/fake.rs"]
mod fake;

use cjin_cases::TestCase;
use cjin_evaluator::Evaluator;
use cjin_execution::Execution;
use cjin_runner::{Ending, RunError, Runner};
use cjin_runner_swift::Swift;
use cjin_tracer_procio::Procio;
use fake::{config, driver, tree, Answer};
use std::fs;

#[test]
fn a_stopped_swift_run_launches_no_more_tests() {
    let tmp = tempfile::tempdir().unwrap();
    let top = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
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
    let ctx = Execution { config: &jin, tracked: &visible, evaluator: &evaluator, state: &state, tracer: &Procio, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
    tracer_fake::settle(&top, Some(state.as_path()));
    let runner = Swift::new(ctx, None);
    let case = TestCase::parse("r:app/Tests/ATests/T.swift::ATests.ATests/testA", &config).unwrap();
    let first = runner.run(&case).unwrap();
    assert_eq!(first.outcome, "pass", "{first:?}");
    let unbuilt = Swift::new(ctx, None);
    unbuilt.list(&config, "app/Sources").unwrap();
    let before = fs::read_to_string(&log).unwrap();
    assert_eq!(before.lines().filter(|line| line.contains(" test --skip-build ")).count(), 1, "{before}");
    cjin_runner::request_stop();
    assert_eq!(unbuilt.prepare(&[(case.clone(), vec![])]).unwrap_err(), RunError::from(Ending::NeverStarted {
        message: "the Swift build was not started, because Jin was told to stop; it runs again on the next call.".into(),
        stop: cjin_runner::StopKind::Refused,
    }));
    let stopped = runner.run_file(&[&case]);
    let after = fs::read_to_string(&log).unwrap();
    assert_eq!(after, before, "a program was launched after the stop");
    assert_eq!(stopped, Err(RunError::from(Ending::NeverStarted {
        message: cjin_runner::refused_by_stop(&case.id), stop: cjin_runner::StopKind::Refused,
    })));
}
