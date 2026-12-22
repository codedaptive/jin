// codechi:test rit
#[path = "swift/fake.rs"]
mod fake;
#[path = "python/fixture.rs"]
mod fixture;

use cjin_cases::{JinConfig, RunnerConfig};
use cjin_evaluator::Evaluator;
use cjin_execution::Execution;
use cjin_runner::Runner;
use cjin_runner_swift::Swift;
use cjin_tracer_procio::Procio;
use fake::{config, driver, tree, Answer};
use std::fs;
use std::time::{Duration, Instant};

#[test]
fn a_requested_stop_interrupts_swift_and_marks_the_next_pytest_listing() {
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
    let (program, _) = driver(&top, &[Answer {
        root: "app", described: Some(described.into()), dumped: Some(dumped.into()),
    }], "", "");
    fs::write(top.join("fake-swift/list.sh"), "sleep 5\n").unwrap();
    let (config, jin) = config(&["app"], &program);
    let state = top.join("state");
    let evaluator = Evaluator::new(&top).excluding(state.clone());
    let ctx = Execution { config: &jin, tracked: &tracked, evaluator: &evaluator, state: &state, tracer: &Procio, tools: None, events: None };
    let ting = ting_fake::Fake::default();
    let runner = Swift::new(ctx, Some(&ting), 1);
    let start = Instant::now();
    let stop = std::thread::spawn(|| {
        std::thread::sleep(Duration::from_millis(300));
        cjin_runner::request_stop();
    });
    let result = runner.list(&config, "app");
    let elapsed = start.elapsed();
    stop.join().unwrap();
    assert!(result.is_err_and(|error| error.stopped()));
    assert!(elapsed < Duration::from_secs(5), "{elapsed:?}");

    fixture::fixture("pytest", &["sample/test_ok.py"], |ctx| {
        fs::write(ctx.evaluator.top().join("sample/test_ok.py"), "def test_ok(): pass\n").unwrap();
        let pytest = cjin_runner_pytest::Pytest::new(ctx);
        let error = pytest.list(&ctx.config.runners[0], "sample").err().expect("the listing after the stop was not refused");
        assert!(error.stopped(), "{error:?}");
        let message = match error {
            cjin_runner::ListingError::Pending { message, .. } | cjin_runner::ListingError::Fatal(message) => message,
        };
        assert_eq!(message, "Listing sample was not started, because Jin was told to stop; it runs again on the next call.");
    });
}
