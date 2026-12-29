// codechi:test rit
use super::fake::{config, driver, tree, Answer};
use super::*;

#[test]
fn a_failed_swift_build_stops_the_listing_with_the_builds_errors() {
    let mut failures = Vec::new();
    for (body, prefix, detail) in [
        ("echo 'error: cannot convert value of type String to Int' >&2; exit 1\n", "1:", Some("error: cannot convert value of type String to Int")),
        ("kill -9 $$\n", "1:", Some("signal SIGKILL")),
    ] {
        let tmp = tempfile::tempdir().unwrap();
        let top = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
        let tracked = tree(&top, &[
            ("app/Package.swift", "import PackageDescription\n"),
            ("app/Sources/A/A.swift", "let value: Int = \"bad\"\n"),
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
        fs::write(top.join("fake-swift/build.sh"), body).unwrap();
        let (config, jin) = config(&["app"], &program);
        let state = top.join("state");
        let evaluator = Evaluator::new(&top).excluding(state.clone()).set_up().unwrap();
        let ctx = Execution { config: &jin, tracked: &tracked, evaluator: &evaluator, state: &state, tracer: &Procio, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
        let ting = ting_fake::Fake::default();
        tracer_fake::settle(&top, Some(state.as_path()));
        let runner = Swift::new(ctx, Some(&ting));
        match runner.list(&config, "app") {
            Err(ListingError::Fatal(message)) => {
                if let Some(detail) = detail { assert!(message.contains(detail), "{message}"); }
                if !message.starts_with(prefix) { failures.push(format!("{body:?}: expected {prefix:?}, got {message:?}")); }
            }
            Err(other) => panic!("expected a fatal build error, got {other:?}"),
            Ok(_) => panic!("listing succeeded after a failed build"),
        }
        let runner = Swift::new(ctx, Some(&ting));
        let case = TestCase::parse("r:app/Tests/ATests/T.swift::ATests.ATests/testA", &config).unwrap();
        match runner.run(&case) {
            Err(RunError { ending: Ending::Fatal(message), .. }) => {
                assert!(message.starts_with(prefix), "{body:?}: expected {prefix:?}, got {message:?}");
                assert!(!message.starts_with("4:1:"), "{message}");
            }
            other => panic!("{body:?}: expected a fatal build error, got {other:?}"),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
