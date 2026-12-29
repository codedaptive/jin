// codechi:test zit
#![cfg(unix)]
use cjin_cases::{JinConfig, RunnerConfig, TestCase};
use cjin_evaluator::Evaluator;
use cjin_execution::Execution;
use cjin_runner::Runner;
use cjin_runner_swift::Swift;
use cjin_ting::Declaration;
use cjin_tracer_procio::Procio;

#[path = "../../cjin-runner-contract/tests/swift/fake.rs"]
mod fake;

#[test]
fn list_cut_short_placement_as_target_and_complete_placement_as_file() {
    let tmp = tempfile::tempdir().unwrap();
    let top = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
    let tracked = fake::tree(&top, &[
        ("app/Package.swift", "package\n"),
        ("app/Tests/ATests/ATests.swift", "test A\n"),
        ("app/Tests/ATests/More.swift", "test B\n"),
        ("app/Sources/Other/Other.swift", "other\n"),
    ]);
    let described = r#"{"dependencies": [], "products": [], "targets": [
        {"c99name": "ATests", "name": "ATests", "path": "Tests/ATests", "sources": ["ATests.swift", "More.swift"], "type": "test"}]}"#;
    let dumped = r#"{"dependencies": [], "products": [], "targets": [
        {"name": "ATests", "type": "test", "path": "Tests/ATests", "exclude": [], "dependencies": []}]}"#;
    let (program, _) = fake::driver(&top, &[fake::Answer {
        root: "app", described: Some(described.into()), dumped: Some(dumped.into()),
    }], "ATests.ATests/testA\nATests.ATests/testB\n", "");
    let (runner_config, jin) = fake::config(&["app"], &program);
    let state = top.join("state");
    let evaluator = Evaluator::new(&top).excluding(state.clone());
    let ctx = Execution { config: &jin, tracked: &tracked, evaluator: &evaluator, state: &state, tracer: &Procio, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
    let ting = ting_fake::Fake {
        declarations: [
            ("testA".into(), vec![Declaration { path: "app/Tests/ATests/ATests.swift".into(), qualified: "ATests::testA".into() }]),
            ("testB".into(), vec![Declaration { path: "app/Tests/ATests/More.swift".into(), qualified: "ATests::testB".into() }]),
        ].into_iter().collect(),
        cut_short: [("testA".into(), "limit".into())].into_iter().collect(),
        ..Default::default()
    };
    let runner = Swift::new(ctx, Some(&ting));
    let id = "r:app/Tests/ATests/::ATests.ATests/testA";
    tracer_fake::settle(&top, Some(&state));
    let listed = runner.list(&runner_config, "app").unwrap();
    assert_eq!(listed.tests, [id, "r:app/Tests/ATests/More.swift::ATests.ATests/testB"]);
    let case = TestCase::parse(id, &runner_config).unwrap();
    for file in ["app/Tests/ATests/ATests.swift", "app/Tests/ATests/More.swift"] {
        assert_eq!(runner.may_hold(&case, file), Some(true), "{file}");
    }
    assert_eq!(runner.may_hold(&case, "app/Sources/Other/Other.swift"), Some(false));
    assert_eq!(runner.holder_of(&case), None);
    assert_eq!(runner.ting_not_ready(), None);
}
