// codechi:test zit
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
fn a_requested_stop_interrupts_swift() {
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
    let (program, _) = driver(&top, &[Answer {
        root: "app", described: Some(described.into()), dumped: Some(dumped.into()),
    }], "", "");
    let marker = top.join("marker");
    fs::write(top.join("fake-swift/list.sh"), format!(": > '{}'\nsleep 5\n", marker.display())).unwrap();
    let (config, jin) = config(&["app"], &program);
    let state = top.join("state");
    let evaluator = Evaluator::new(&top).excluding(state.clone()).set_up().unwrap();
    let ctx = Execution { config: &jin, tracked: &tracked, evaluator: &evaluator, state: &state, tracer: &Procio, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
    let ting = ting_fake::Fake::default();
    tracer_fake::settle(&top, Some(state.as_path()));
    let runner = Swift::new(ctx, Some(&ting));
    let start = Instant::now();
    let (cancel, cancelled) = std::sync::mpsc::channel::<()>();
    let stop = std::thread::spawn(move || {
        let until = Instant::now() + Duration::from_secs(60);
        while !marker.exists() {
            if cancelled.try_recv().is_ok() || Instant::now() >= until { return false; }
            std::thread::sleep(Duration::from_millis(10));
        }
        cjin_runner::request_stop();
        true
    });
    let result = runner.list(&config, "app");
    let elapsed = start.elapsed();
    let _ = cancel.send(());
    assert!(stop.join().unwrap(), "listing did not reach its child: {:?}", result.as_ref().err());
    let error = result.err().expect("the stop did not interrupt the Swift listing");
    assert!(matches!(error, ListingError::Pending { stop: Some(StopKind::Ended), .. }), "{error:?}");
    assert!(elapsed < Duration::from_secs(5), "{elapsed:?}");
}
