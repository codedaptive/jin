// codechi:test rit
use super::fake::{config, driver, tree, Answer};
use super::*;

#[test]
fn a_failed_swift_build_stops_the_listing_with_the_builds_errors() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let visible = tree(&top, &[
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
    fs::write(top.join("fake-swift/build.sh"), "echo 'error: cannot convert value of type String to Int' >&2; exit 1\n").unwrap();
    let (config, jin) = config(&["app"], &program);
    let state = top.join("state");
    let evaluator = Evaluator::new(&top).excluding(state.clone());
    let ctx = Execution { config: &jin, tracked: &visible, evaluator: &evaluator, state: &state, tracer: &Procio, tools: None, events: None };
    let ting = ting_fake::Fake::default();
    let runner = Swift::new(ctx, &visible, Some(&ting), 1);
    match runner.list(&config, "app") {
        Err(ListingError::Fatal(message)) => assert!(message.contains("error: cannot convert value of type String to Int"), "{message}"),
        Err(other) => panic!("expected a fatal build error, got {other:?}"),
        Ok(_) => panic!("listing succeeded after a failed build"),
    }
}
