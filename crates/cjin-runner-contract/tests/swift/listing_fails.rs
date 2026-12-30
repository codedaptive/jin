// codechi:test rit
use super::fake::{config, driver, tree, Answer};
use super::*;
use cjin_runner::RunFault;

#[test]
fn failed_swift_learn_calls_stop_the_listing_and_leave_other_roots_running() {
    let mut failures = Vec::new();
    for (name, describe, dump, places, command) in [
        ("describe", false, true, false, Some("describe")),
        ("dump-package in list", true, false, false, Some("dump-package")),
        ("dump-package in places", true, false, true, Some("dump-package")),
    ] {
        let tmp = tempfile::tempdir().unwrap();
        let top = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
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
        let ctx = Execution { config: &jin, tracked: &tracked, evaluator: &evaluator, state: &state, tracer: &Procio, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
        let ting = ting_fake::Fake::default();
        tracer_fake::settle(&top, Some(state.as_path()));
        let runner = Swift::new(ctx, Some(&ting));
        let message = if places {
            match cjin_runner_swift::places(&top, "app", Some(&program), &state) {
                Err(RunFault::Failed(message)) => Some(message),
                Err(other) => { failures.push(format!("{name}: expected a failure, got {other:?}")); None }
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
            if message.contains("tool-failed") { failures.push(format!("{name}: unexpected tool-failed: {message:?}")); }
            if !message.contains("cannot be accessed") { failures.push(format!("{name}: missing tool output: {message:?}")); }
            if let Some(command) = command {
                if !message.contains(command) { failures.push(format!("{name}: missing {command}: {message:?}")); }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn undescribable_local_dependency_stops_the_listing() {
    let tmp = tempfile::tempdir().unwrap();
    let top = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
    let tracked = tree(&top, &[
        ("app/Package.swift", "import PackageDescription\n"),
        ("app/Sources/A/A.swift", "public struct A {}\n"),
        ("app/Tests/ATests/T.swift", "import A\n"),
        ("dep/Package.swift", "import PackageDescription\n"),
    ]);
    let described = format!(r#"{{"dependencies": [{{"type": "fileSystem", "identity": "dep", "path": "{}"}}], "products": [], "targets": [
        {{"c99name": "ATests", "name": "ATests", "path": "Tests/ATests", "sources": ["T.swift"], "target_dependencies": ["A"], "product_dependencies": ["Dep"], "type": "test"}},
        {{"c99name": "A", "name": "A", "path": "Sources/A", "sources": ["A.swift"], "type": "library"}}]}}"#, top.join("dep").display());
    let dumped = r#"{"dependencies": [], "products": [], "targets": [
        {"name": "ATests", "type": "test", "path": null, "exclude": [], "dependencies": [{"byName": ["A", null]}, {"product": ["Dep", "dep"]}]},
        {"name": "A", "type": "regular", "path": null, "exclude": [], "dependencies": []}]}"#;
    let (program, _) = driver(&top, &[
        Answer { root: "app", described: Some(described), dumped: Some(dumped.into()) },
        Answer { root: "dep", described: None, dumped: None },
    ], "", "");
    let (config, jin) = config(&["app"], &program);
    let state = top.join("state");
    let evaluator = Evaluator::new(&top).excluding(state.clone()).set_up().unwrap();
    let ctx = Execution { config: &jin, tracked: &tracked, evaluator: &evaluator, state: &state, tracer: &Procio, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
    let ting = ting_fake::Fake::default();
    tracer_fake::settle(&top, Some(state.as_path()));
    let runner = Swift::new(ctx, Some(&ting));
    let result = runner.list(&config, "app");
    assert!(matches!(&result, Err(ListingError::Fatal(message))
        if message.starts_with("1:") && message.contains("cannot be accessed")), "{:?}", result.map(|found| found.tests));
}

#[test]
fn unplaced_listed_name_stays_listing_incomplete() {
    let tmp = tempfile::tempdir().unwrap();
    let top = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
    let tracked = tree(&top, &[
        ("app/Package.swift", "import PackageDescription\n"),
        ("app/Sources/A/A.swift", "public struct A {}\n"),
        ("app/Tests/ATests/T.swift", "import A\n"),
    ]);
    let described = r#"{"dependencies": [], "products": [], "targets": [
        {"c99name": "ATests", "name": "ATests", "path": "Tests/ATests", "sources": ["T.swift"], "target_dependencies": ["A"], "type": "test"},
        {"c99name": "A", "name": "A", "path": "Sources/A", "sources": ["A.swift"], "type": "library"}]}"#;
    let dumped = r#"{"dependencies": [], "products": [], "targets": [
        {"name": "ATests", "type": "test", "path": null, "exclude": [], "dependencies": [{"byName": ["A", null]}]},
        {"name": "A", "type": "regular", "path": null, "exclude": [], "dependencies": []}]}"#;
    let (program, _) = driver(&top, &[
        Answer { root: "app", described: Some(described.into()), dumped: Some(dumped.into()) },
    ], "OtherTests.SomeTests/testX\n", "");
    let (config, jin) = config(&["app"], &program);
    let state = top.join("state");
    let evaluator = Evaluator::new(&top).excluding(state.clone()).set_up().unwrap();
    let ctx = Execution { config: &jin, tracked: &tracked, evaluator: &evaluator, state: &state, tracer: &Procio, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
    let ting = ting_fake::Fake::default();
    tracer_fake::settle(&top, Some(state.as_path()));
    let runner = Swift::new(ctx, Some(&ting));
    let result = runner.list(&config, "app");
    assert!(matches!(&result, Err(ListingError::Pending { message, stop: None, faults, tracer_reason: None, .. })
        if faults.is_empty() && message.contains("listing is incomplete")), "{:?}", result.map(|found| found.tests));
}

#[test]
fn missing_swift_is_a_tool_fault_at_each_learn_site() {
    let mut failures = Vec::new();
    for (places, command) in [(false, "describe"), (true, "dump-package")] {
        let tmp = tempfile::tempdir().unwrap();
        let top = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
        let tracked = tree(&top, &[("app/Package.swift", "import PackageDescription\n")]);
        let missing = top.join("no-swift/swift").to_string_lossy().into_owned();
        let (config, jin) = config(&["app"], &missing);
        let state = top.join("state");
        let evaluator = Evaluator::new(&top).excluding(state.clone()).set_up().unwrap();
        let ctx = Execution { config: &jin, tracked: &tracked, evaluator: &evaluator, state: &state, tracer: &Procio, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
        let ting = ting_fake::Fake::default();
        let runner = Swift::new(ctx, Some(&ting));
        let message = if places {
            match cjin_runner_swift::places(&top, "app", Some(&missing), &state) {
                Err(RunFault::Failed(message)) => Some(message),
                Err(other) => { failures.push(format!("{command}: expected a failure, got {other:?}")); None }
                Ok(_) => { failures.push(format!("{command}: expected an error")); None }
            }
        } else {
            match runner.list(&config, "app") {
                Err(ListingError::Pending { message, faults, stop: None, unkept: None, tracer_reason: None, .. }) => {
                    let [met]: [_; 1] = faults.try_into().unwrap();
                    assert_eq!(message, met.cause);
                    assert_eq!(met.fault.reason, "tool-missing");
                    assert!(met.cause.contains(command), "{message}");
                    assert!(met.cause.contains(&missing), "{message}");
                    None
                }
                Err(other) => { failures.push(format!("{command}: expected a tool fault, got {other:?}")); None }
                Ok(_) => { failures.push(format!("{command}: expected a tool fault, got success")); None }
            }
        };
        if let Some(message) = message {
            if !message.starts_with("4:") { failures.push(format!("{command}: expected 4: prefix, got {message:?}")); }
            if !message.contains("tool fault: tool-missing") { failures.push(format!("{command}: missing tool fault: {message:?}")); }
            if !message.contains(command) { failures.push(format!("{command}: missing command: {message:?}")); }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
