// codechi:test rit
use super::fake::{config, driver, tree, Answer};
use super::*;

#[test]
fn failed_swift_learn_calls_stop_the_listing_and_leave_other_roots_running() {
    let mut failures = Vec::new();
    for (name, describe, dump, places, command) in [
        ("describe", false, true, false, Some("describe")),
        ("dump-package in list", true, false, false, Some("dump-package")),
        ("dump-package in places", true, false, true, None),
    ] {
        let tmp = tempfile::tempdir().unwrap();
        let top = tmp.path().canonicalize().unwrap();
        let tracked = tree(&top, &[
            ("app/Package.swift", "import PackageDescription\n"),
            ("good/Package.swift", "import PackageDescription\n"),
            ("good/Sources/A/A.swift", "public struct A {}\n"),
            ("good/Tests/ATests/T.swift", "import A\n"),
        ]);
        let described = r#"{"dependencies": [], "products": [], "targets": [
        {"c99name": "ATests", "name": "ATests", "path": "Tests/ATests", "sources": ["T.swift"], "target_dependencies": ["A"], "type": "test"},
        {"c99name": "A", "name": "A", "path": "Sources/A", "sources": ["A.swift"], "type": "library"}]}"#;
        let dumped = r#"{"dependencies": [], "products": [], "targets": [
        {"name": "ATests", "type": "test", "path": null, "exclude": [], "dependencies": [{"byName": ["A", null]}]},
        {"name": "A", "type": "regular", "path": null, "exclude": [], "dependencies": []}]}"#;
        let (program, _) = driver(&top, &[
            Answer { root: "app", described: describe.then(|| described.into()), dumped: dump.then(|| dumped.into()) },
            Answer { root: "good", described: Some(described.into()), dumped: Some(dumped.into()) },
        ], "", "");
        let (config, jin) = config(&["app", "good"], &program);
        let state = top.join("state");
        let evaluator = Evaluator::new(&top).excluding(state.clone()).set_up().unwrap();
        let ctx = Execution { config: &jin, tracked: &tracked, evaluator: &evaluator, state: &state, tracer: &Procio, tools: None, events: None };
        let ting = ting_fake::Fake::default();
        tracer_fake::settle(&top, Some(state.as_path()));
        let runner = Swift::new(ctx, Some(&ting), 1);
        let message = if places {
            match cjin_runner_swift::places(&top, "app", Some(&program), &state) {
                Err(message) => Some(message),
                Ok(_) => { failures.push(format!("{name}: expected an error")); None }
            }
        } else {
            let message = match runner.list(&config, "app") {
                Err(ListingError::Fatal(message)) => Some(message),
                Err(other) => { failures.push(format!("{name}: expected a fatal error, got {other:?}")); None }
                Ok(_) => { failures.push(format!("{name}: expected a fatal error, got success")); None }
            };
            if let Err(error) = runner.list(&config, "good") {
                failures.push(format!("{name}: the good root failed: {error:?}"));
            }
            message
        };
        if let Some(message) = message {
            if !message.starts_with("1:") { failures.push(format!("{name}: expected 1: prefix, got {message:?}")); }
            if !message.contains("cannot be accessed") { failures.push(format!("{name}: missing tool output: {message:?}")); }
            if let Some(command) = command {
                if !message.contains(command) { failures.push(format!("{name}: missing {command}: {message:?}")); }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
