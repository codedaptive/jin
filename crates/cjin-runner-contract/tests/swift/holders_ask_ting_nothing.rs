// codechi:test rit
use super::fake::{config, driver, tree, Answer};
use super::*;
use cjin_ting::{Declaration, NotReady, Passage, Reach, TestFile, Ting, TingError};
use std::collections::BTreeMap;
use std::fs;

struct NoTing;

impl Ting for NoTing {
    fn ready(&self) -> Result<(), NotReady> { panic!("Ting was asked") }
    fn check_fresh(&self, _: std::time::Instant, _: &std::collections::BTreeSet<String>) -> Result<(), TingError> { panic!("Ting was asked") }
    fn test_files(&self, _: &std::collections::BTreeSet<String>) -> Result<Vec<TestFile>, TingError> { panic!("Ting was asked") }
    fn reach(&self, _: &[String]) -> Result<Reach, TingError> { panic!("Ting was asked") }
    fn passage(&self, _: &str, _: &[String]) -> Result<Passage, TingError> { panic!("Ting was asked") }
    fn dependents(&self, _: &[String], _: &[String]) -> Result<Reach, TingError> { panic!("Ting was asked") }
    fn declared_all(&self, _: &[String], _: &str, _: std::time::Instant) -> Result<BTreeMap<String, Result<Vec<Declaration>, NotReady>>, TingError> { panic!("Ting was asked") }
    fn mentioned_all(&self, _: &[String], _: &str, _: std::time::Instant) -> Result<BTreeMap<String, Result<Vec<String>, NotReady>>, TingError> { panic!("Ting was asked") }
}

fn described(sources: &str) -> String {
    format!(r#"{{"dependencies": [], "products": [], "targets": [
        {{"c99name": "ATests", "name": "ATests", "path": "Tests/ATests", "sources": [{sources}], "type": "test"}}]}}"#)
}

fn with_runner(saved: bool, check: impl FnOnce(&Swift<'_>, &TestCase)) {
    let tmp = tempfile::tempdir().unwrap();
    let top = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
    let tracked = tree(&top, &[
        ("app/Package.swift", "package\n"),
        ("app/Tests/ATests/ATests.swift", "test A\n"),
        ("app/Tests/ATests/More.swift", "test B\n"),
        ("app/Sources/Other/Other.swift", "other\n"),
    ]);
    let dumped = r#"{"dependencies": [], "products": [], "targets": [
        {"name": "ATests", "type": "test", "path": "Tests/ATests", "exclude": [], "dependencies": []}]}"#;
    let sources = if saved { r#""ATests.swift""# } else { r#""ATests.swift", "More.swift""# };
    let (program, _) = driver(&top, &[Answer { root: "app", described: Some(described(sources)), dumped: Some(dumped.into()) }],
        "ATests.ATests/testA\n", "");
    let (runner_config, jin) = config(&["app"], &program);
    let state = top.join("state");
    let evaluator = Evaluator::new(&top).excluding(state.clone()).set_up().unwrap();
    let ctx = Execution { config: &jin, tracked: &tracked, evaluator: &evaluator, state: &state, tracer: &Procio, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
    let id = "r:app/Tests/ATests/::ATests.ATests/testA";
    tracer_fake::settle(&top, Some(state.as_path()));
    if saved {
        let ting = ting_fake::Fake::default();
        let listed = Swift::new(ctx, Some(&ting)).list(&runner_config, "app").unwrap();
        assert_eq!(listed.tests, [id]);
        fs::write(top.join("fake-swift/0-describe.json"), described(r#""ATests.swift", "More.swift""#)).unwrap();
        tracer_fake::settle(&top, Some(state.as_path()));
    }
    let runner = Swift::new(ctx, Some(&NoTing));
    let case = TestCase::parse(id, &runner_config).unwrap();
    check(&runner, &case);
}

#[test]
fn may_hold_unsaved() {
    with_runner(false, |runner, case| {
        assert_eq!(runner.may_hold(case, "app/Tests/ATests/ATests.swift"), Some(true));
        assert_eq!(runner.may_hold(case, "app/Tests/ATests/More.swift"), Some(true));
        assert_eq!(runner.may_hold(case, "app/Sources/Other/Other.swift"), Some(false));
    });
}

#[test]
fn may_hold_saved() {
    with_runner(true, |runner, case| {
        assert_eq!(runner.may_hold(case, "app/Tests/ATests/ATests.swift"), Some(true));
        assert_eq!(runner.may_hold(case, "app/Tests/ATests/More.swift"), Some(false));
        assert_eq!(runner.may_hold(case, "app/Sources/Other/Other.swift"), Some(false));
    });
}

#[test]
fn holder_of_unsaved() {
    with_runner(false, |runner, case| assert_eq!(runner.holder_of(case), None));
}

#[test]
fn holder_of_saved() {
    with_runner(true, |runner, case| assert_eq!(runner.holder_of(case).as_deref(), Some("app/Tests/ATests/ATests.swift")));
}
