use super::fake::{config, driver, tree, Answer};
use super::*;
use cjin_rows::RowSource;

#[test]
fn untraced_run_carries_declared_outside_files_and_detects_changes() {
    let mut wrong = Vec::new();
    for (label, changed) in [("changed", true), ("unchanged", false)] {
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path().canonicalize().unwrap();
        let top = base.join("repo");
        let outside = base.join("config");
        fs::create_dir_all(&outside).unwrap();
        let file = outside.join("settings.toml");
        fs::write(&file, "initial\n").unwrap();
        let file = file.canonicalize().unwrap();
        let visible = tree(&top, &[
            ("app/Package.swift", "import PackageDescription\n"),
            ("app/Sources/A/A.swift", "public func a() {}\n"),
            ("app/Tests/ATests/T.swift", "import A\n"),
        ]);
        let described = r#"{"dependencies": [], "products": [], "targets": [
            {"c99name": "ATests", "name": "ATests", "path": "Tests/ATests", "sources": ["T.swift"], "target_dependencies": ["A"], "type": "test"},
            {"c99name": "A", "name": "A", "path": "Sources/A", "sources": ["A.swift"], "type": "library"}]}"#;
        let dumped = r#"{"dependencies": [], "products": [], "targets": [
            {"name": "ATests", "type": "test", "path": null, "exclude": [], "dependencies": [{"byName": ["A", null]}]},
            {"name": "A", "type": "regular", "path": null, "exclude": [], "dependencies": []}]}"#;
        let change = if changed { format!("printf 'changed\\n' > '{}'\n", file.display()) } else { String::new() };
        let run = format!("{change}echo \"Test Case '-[ATests.ATests testA]' started.\"\necho \"Test Case '-[ATests.ATests testA]' passed (0.001 seconds).\"\n");
        let (program, _) = driver(&top, &[Answer {
            root: "app", described: Some(described.into()), dumped: Some(dumped.into()),
        }], "ATests.ATests/testA\n", &run);
        let (runner_config, jin) = config(&["app"], &program);
        let state = top.join("state");
        let name = file.to_str().unwrap().to_string();
        let evaluator = Evaluator::new(&top).excluding(state.clone()).with_outside(&[name.clone()]);
        let ctx = Execution { config: &jin, tracked: &visible, evaluator: &evaluator, state: &state, tracer: &Procio, tools: None, events: None };
        let ting = ting_fake::Fake::default();
        let runner = Swift::new(ctx, &visible, Some(&ting), 1);
        let case = TestCase::parse("r:app/Tests/ATests/T.swift::ATests.ATests/testA", &runner_config).unwrap();
        match (changed, runner.run_file(&[&case])) {
            (true, Err(RunError::Pending { tree_changed: true, retry_on_change: None, .. })) => {}
            (false, Ok(runs)) if runs.len() == 1 && runs[0].outcome == "pass"
                && runs[0].rows.contains(&evaluator.now(cjin_rows::OUT, &name)) => {}
            (_, other) => wrong.push(format!("{label}: {other:?}")),
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
