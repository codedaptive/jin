// codechi:test rit
#![cfg(unix)]
#[path = "swift/fake.rs"]
mod fake;

use cjin_evaluator::Evaluator;
use cjin_execution::Execution;
use cjin_runner::{ListingError, Runner, StopKind};
use cjin_runner_swift::Swift;
use cjin_tracer_procio::Procio;
use fake::{config, driver, tree, Answer};
use std::fs;
use std::time::{Duration, Instant};

#[test]
fn a_swift_build_stopped_at_the_bound_leaves_the_listing_pending() {
    let tmp = tempfile::tempdir().unwrap();
    let top = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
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
    let evaluator = Evaluator::new(&top).excluding(state.clone()).set_up().unwrap();
    let ctx = Execution { config: &jin, tracked: &tracked, evaluator: &evaluator, state: &state, tracer: &Procio, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
    let ting = ting_fake::Fake::default();
    tracer_fake::settle(&top, Some(state.as_path()));
    cjin_runner::set_limits(Duration::from_secs(30), Duration::from_secs(5));
    let own_runner = Swift::new(ctx, Some(&ting));
    let before = Instant::now();
    match own_runner.list(&config, "app") {
        Err(ListingError::Pending { faults, stop, .. }) => {
            assert_eq!(stop, None);
            assert_eq!(faults.len(), 1);
            assert_eq!(faults[0].fault.reason, "build-timeout");
            assert!((before + Duration::from_secs(5)..=Instant::now()).contains(&faults[0].met));
        }
        Err(other) => panic!("expected a pending listing with a build timeout, got {other:?}"),
        Ok(_) => panic!("listing succeeded after the build timed out"),
    }
    let calls = fs::read_to_string(&log).unwrap();
    assert_eq!(calls.matches("build --build-tests").count(), 1, "{calls}");
    let runner = Swift::new(ctx, Some(&ting));
    cjin_runner::bound_invocation(Instant::now() + Duration::from_secs(3));
    match runner.list(&config, "app") {
        Err(ListingError::Pending { message, stop, .. }) => {
            assert_eq!(stop, Some(StopKind::Bound), "{message}");
            assert!(!message.starts_with("4:"), "{message}");
            assert!(message.contains("was stopped at the bound"), "{message}");
            assert!(!message.contains("the Swift build of the tests"), "{message}");
        }
        Err(other) => panic!("expected a pending listing, got {other:?}"),
        Ok(_) => panic!("listing succeeded after the build timed out"),
    }
    let calls = fs::read_to_string(log).unwrap();
    assert_eq!(calls.matches("build --build-tests").count(), 2, "{calls}");
}
