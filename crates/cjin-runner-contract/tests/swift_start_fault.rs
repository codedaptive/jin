// codechi:test zit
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
fn swift_missing_after_build_names_the_test_command_and_slower_path() {
    let tmp = tempfile::tempdir().unwrap();
    let top = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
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
    let ctx = Execution { config: &jin, tracked: &visible, evaluator: &evaluator, state: &state, tracer: &Procio, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
    tracer_fake::settle(&top, Some(state.as_path()));
    let runner = Swift::new(ctx, None);
    let case = TestCase::parse("r:app/Tests/ATests/T.swift::ATests.ATests/testT", &config).unwrap();
    runner.prepare(&[(case.clone(), vec![])]).unwrap();
    fs::remove_file(&program).unwrap();
    tracer_fake::settle(&top, Some(state.as_path()));
    let scratch = fs::read_to_string(top.join("app/scratch")).unwrap();
    assert_eq!(runner.notes().iter().filter(|note| note.contains("state folder")).count(), 1);
    let xml = state.join(format!("swift-{}-0.xml", std::process::id()));
    let error = runner.run(&case).unwrap_err();
    let RunError { ending: Ending::Fatal(cause), faults, .. } = error else { panic!("{error:?}") };
    let [met] = faults.as_slice() else { panic!("{faults:?}") };
    assert_eq!(cause, format!(
        "{program}: {program} test --skip-build --scratch-path {scratch} --cache-path {} --filter ^ATests\\.ATests/testT$ --xunit-output {}: not installed",
        state.join("swift/package-cache").display(), xml.display()
    ));
    assert_eq!(met.cause, cause);
    assert_eq!(met.fault.reason, "tool-missing");
    assert_eq!(met.fault.slower_path, format!("{program} installed, then the same command"));
}
