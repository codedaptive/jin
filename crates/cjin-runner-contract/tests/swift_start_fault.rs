// codechi:test zit
#![cfg(unix)]
#[path = "swift/fake.rs"]
mod fake;

use cjin_cases::{JinConfig, RunnerConfig, TestCase};
use cjin_evaluator::Evaluator;
use cjin_execution::Execution;
use cjin_runner::{RunError, Runner};
use cjin_runner_swift::Swift;
use cjin_tracer_procio::Procio;
use fake::{config, driver, tree, Answer};
use std::fs;

#[test]
fn swift_missing_after_build_names_the_test_command_and_slower_path() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let visible = tree(&top, &[("app/Package.swift", ""), ("app/Tests/ATests/T.swift", "")]);
    let (program, _) = driver(&top, &[Answer {
        root: "app",
        described: Some(r#"{"dependencies":[],"products":[],"targets":[{"c99name":"ATests","name":"ATests","path":"Tests/ATests","sources":["T.swift"],"target_dependencies":[],"type":"test"}]}"#.into()),
        dumped: Some(r#"{"dependencies":[],"products":[],"targets":[{"name":"ATests","type":"test","path":null,"exclude":[],"dependencies":[]}]}"#.into()),
    }], "", "");
    fs::write(top.join("fake-swift/build.sh"), "printf %s \"$4\" > scratch\n").unwrap();
    let (config, jin) = config(&["app"], &program);
    let state = top.join("state");
    let evaluator = Evaluator::new(&top).excluding(state.clone()).set_up().unwrap();
    let ctx = Execution { config: &jin, tracked: &visible, evaluator: &evaluator, state: &state, tracer: &Procio, tools: None, events: None };
    tracer_fake::settle(&top, Some(state.as_path()));
    let runner = Swift::new(ctx, None, 1);
    let case = TestCase::parse("r:app/Tests/ATests/T.swift::ATests.ATests/testT", &config).unwrap();
    runner.prepare(&[(case.clone(), vec![])], 1).unwrap();
    fs::remove_file(&program).unwrap();
    tracer_fake::settle(&top, Some(state.as_path()));
    let scratch = fs::read_to_string(top.join("app/scratch")).unwrap();
    assert_eq!(runner.notes().iter().filter(|note| note.contains("state folder")).count(), 1);
    let xml = state.join(format!("swift-{}-0.xml", std::process::id()));
    assert_eq!(runner.run(&case).unwrap_err(), RunError::Fatal(format!(
        "4:{program}: {program} test --skip-build --scratch-path {scratch} --cache-path {} --filter ^ATests\\.ATests/testT$ --xunit-output {}: not installed\ntool fault: tool-missing; slower path: {program} installed, then the same command",
        state.join("swift/package-cache").display(), xml.display()
    )));
}
