// codechi:test rit
use super::fake::{config, driver, tree, Answer};
use super::*;

#[test]
fn failed_listing_stops_its_root_and_preserves_other_roots() {
    let mut failures = Vec::new();
    for (name, hook, expected) in [
        ("exit", "echo only_list_broke >&2; exit 1", "only_list_broke"),
        ("signal", "kill -9 $$", "with signal SIGKILL"),
        ("bound", "echo 'was stopped at the bound --within gave this invocation' >&2; exit 1", "was stopped at the bound"),
    ] {
        let tmp = tempfile::tempdir().unwrap();
        let top = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
        let tracked = tree(&top, &[
            ("app/Package.swift", "import PackageDescription\n"),
            ("app/Sources/A/A.swift", "public struct A {}\n"),
            ("app/Tests/ATests/T.swift", "import A\n"),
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
            Answer { root: "app", described: Some(described.into()), dumped: Some(dumped.into()) },
            Answer { root: "good", described: Some(described.into()), dumped: Some(dumped.into()) },
        ], "", "");
        fs::write(top.join("fake-swift/list.sh"), format!("if [ \"$PWD\" = '{}' ]; then {hook}; fi\n", top.join("app").display())).unwrap();
        let (config, jin) = config(&["app", "good"], &program);
        let state = top.join("state");
        let evaluator = Evaluator::new(&top).excluding(state.clone()).set_up().unwrap();
        let ctx = Execution { config: &jin, tracked: &tracked, evaluator: &evaluator, state: &state, tracer: &Procio, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
        let ting = ting_fake::Fake::default();
        tracer_fake::settle(&top, Some(&state));
        let runner = Swift::new(ctx, Some(&ting));
        match runner.list(&config, "app") {
            Err(ListingError::Fatal(message)) if message.starts_with("1:") && message.contains(expected) => {}
            other => failures.push(format!("{name}: unexpected app listing {:?}", other.map(|found| found.tests))),
        }
        if let Err(error) = runner.list(&config, "good") {
            failures.push(format!("{name}: good root failed: {error:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
