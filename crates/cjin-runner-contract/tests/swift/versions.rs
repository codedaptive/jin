// codechi:test rit
use super::fake::{config, driver, tree, Answer};
use super::*;

fn check_swift_versions(version: Option<&str>, expected: Option<&[(&str, &str)]>) {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let visible = tree(&top, &[
        ("app/Package.swift", "package\n"),
        ("app/Sources/L/L.swift", "public func l() -> Int { 1 }\n"),
        ("app/Tests/LTests/LTests.swift", "test\n"),
    ]);
    let described = r#"{"dependencies": [], "products": [], "targets": [
        {"c99name": "LTests", "name": "LTests", "path": "Tests/LTests", "sources": ["LTests.swift"], "target_dependencies": ["L"], "type": "test"},
        {"c99name": "L", "name": "L", "path": "Sources/L", "sources": ["L.swift"], "type": "library"}]}"#;
    let dumped = r#"{"dependencies": [], "products": [], "targets": [
        {"name": "LTests", "type": "test", "path": "Tests/LTests", "exclude": [], "dependencies": [{"byName": ["L", null]}]},
        {"name": "L", "type": "regular", "path": "Sources/L", "exclude": [], "dependencies": []}]}"#;
    let run = "echo \"Test Case '-[LTests.LTests testL]' started.\"\necho \"Test Case '-[LTests.LTests testL]' passed (0.001 seconds).\"\n";
    let (program, log) = driver(&top, &[Answer { root: "app", described: Some(described.into()), dumped: Some(dumped.into()) }], "LTests.LTests/testL\n", run);
    if let Some(version) = version {
        fs::write(top.join("fake-swift/version"), version).unwrap();
    }
    let (runner_config, jin) = config(&["app"], &program);
    let state = top.join("state");
    let evaluator = Evaluator::new(&top).excluding(state.clone());
    let ctx = Execution { config: &jin, tracked: &visible, evaluator: &evaluator, state: &state, tracer: &Procio, tools: None, events: None };
    let at = vec![Declaration { path: "app/Tests/LTests/LTests.swift".into(), qualified: "LTests::testL".into() }];
    let ting = ting_fake::Fake { declarations: [("testL".to_string(), at)].into(), ..Default::default() };
    let runner = Swift::new(ctx, &visible, Some(&ting), 1);
    let case = TestCase::parse("r:app/Tests/LTests/LTests.swift::LTests.LTests/testL", &runner_config).unwrap();
    runner.prepare(&[(case.clone(), Vec::new())], 1).unwrap();
    crate::versions::check_versions(&runner, &runner_config, || {
        let calls = fs::read_to_string(&log).unwrap_or_default();
        assert!(!calls.lines().any(|line| line.ends_with(" --version")), "{calls}");
        assert_passed(&runner.run(&case).unwrap());
    }, expected);
    let calls = fs::read_to_string(&log).unwrap();
    assert_eq!(calls.lines().filter(|line| line.ends_with(" --version")).count(), 1, "{calls}");
}

#[test]
fn swift_tool_versions_follow_a_run() {
    check_swift_versions(
        Some("swift-driver version: 1.115 Apple Swift version 6.0.3 (swiftlang-6.0.3.1.10 clang-1600.0.30.1)\nTarget: arm64-apple-macosx15.0\n"),
        Some(&[("swift", "6.0.3 (swiftlang-6.0.3.1.10 clang-1600.0.30.1)")]),
    );
}

#[test]
fn swift_failed_version_question_does_not_fail_the_run() {
    check_swift_versions(None, None);
}
