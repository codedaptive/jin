// codechi:test rit
use super::fake::{config, driver, tree, Answer};
use super::*;
use cjin_ting::{NotReady, Passage, Reach, TestFile, Ting, TingError};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Default)]
struct CountingTing {
    calls: AtomicUsize,
}

impl Ting for CountingTing {
    fn test_files(&self, _: &std::collections::BTreeSet<String>) -> Result<Vec<TestFile>, TingError> { unreachable!() }
    fn reach(&self, _: &[String]) -> Result<Reach, TingError> { unreachable!() }
    fn passage(&self, _: &str, _: &[String]) -> Result<Passage, TingError> { unreachable!() }

    fn declared_all(&self, names: &[String], folder: &str, _: std::time::Instant) -> Result<BTreeMap<String, Result<Vec<Declaration>, NotReady>>, TingError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Ok(names.iter().map(|name| {
            let file = match name.as_str() {
                "testA" => Some("app/Tests/ATests/A.swift"),
                "testB" if folder == "app/Tests/BTests" => Some("app/Tests/BTests/B.swift"),
                "testB" => Some("app/Tests/ATests/B.swift"),
                "testC" => Some("app/Tests/ATests/C.swift"),
                _ => None,
            };
            let declarations = file.into_iter().map(|path| Declaration {
                path: path.into(), qualified: format!("{}::{name}", folder.rsplit('/').next().unwrap()),
            }).collect();
            (name.clone(), Ok(declarations))
        }).collect())
    }
}

#[test]
fn one_swift_instance_lists_file_roots_of_one_target_once() {
    let tmp = tempfile::tempdir().unwrap();
    let top = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
    let tracked = tree(&top, &[
        ("app/Package.swift", "package\n"),
        ("app/Tests/ATests/A.swift", "test A\n"),
        ("app/Tests/ATests/B.swift", "test B\n"),
        ("app/Tests/ATests/C.swift", "test C\n"),
    ]);
    let described = r#"{"dependencies": [], "products": [], "targets": [
        {"c99name": "ATests", "name": "ATests", "path": "Tests/ATests", "sources": ["A.swift", "B.swift", "C.swift"], "type": "test"}]}"#;
    let dumped = r#"{"dependencies": [], "products": [], "targets": [
        {"name": "ATests", "type": "test", "path": "Tests/ATests", "exclude": [], "dependencies": []}]}"#;
    let (program, log) = driver(&top, &[Answer { root: "app", described: Some(described.into()), dumped: Some(dumped.into()) }],
        "ATests.ATests/testA\nATests.ATests/testB\nATests.ATests/testC\n",
        "echo \"Test Case '-[ATests.ATests testA]' passed (0.001 seconds).\"\nexit 0\n");
    let (runner_config, jin) = config(&["app"], &program);
    let state = top.join("state");
    let evaluator = Evaluator::new(&top).excluding(state.clone()).set_up().unwrap();
    let ctx = Execution { config: &jin, tracked: &tracked, evaluator: &evaluator, state: &state, tracer: &Procio, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
    let ting = CountingTing::default();
    tracer_fake::settle(&top, Some(state.as_path()));
    let runner = Swift::new(ctx, Some(&ting));
    let root_a = "app/Tests/ATests/A.swift";
    let id_a = "r:app/Tests/ATests/A.swift::ATests.ATests/testA";
    let first = runner.list(&runner_config, root_a).unwrap();
    assert_eq!(first.tests, [id_a]);
    for (root, expected) in [
        ("app/Tests/ATests/B.swift", "r:app/Tests/ATests/B.swift::ATests.ATests/testB"),
        ("app/Tests/ATests/C.swift", "r:app/Tests/ATests/C.swift::ATests.ATests/testC"),
    ] {
        assert_eq!(runner.list(&runner_config, root).unwrap().tests, [expected]);
    }
    let calls = || (
        fs::read_to_string(&log).unwrap().lines().filter(|line| line.contains(" test list")).count(),
        ting.calls.load(Ordering::SeqCst),
    );
    let builds = || fs::read_to_string(&log).unwrap().lines().filter(|line| line.contains(" build --build-tests")).count();
    assert_eq!(calls(), (1, 1));
    runner.prepare(&[]).unwrap();
    let case = TestCase::parse(id_a, &runner_config).unwrap();
    assert!(runner.run_file(&[&case]).is_ok());
    assert_eq!(runner.list(&runner_config, root_a).unwrap().tests, [id_a]);
    assert_eq!(calls(), (1, 1));
    assert_eq!(builds(), 1);

    fs::write(top.join(root_a), "changed test A\n").unwrap();
    ctx.evaluator.forget();
    tracer_fake::settle(&top, Some(state.as_path()));
    assert_eq!(runner.builds_from(&case, root_a), Some(true));
    let runs = runner.run_file(&[&case]);
    assert_eq!(builds(), 2);
    assert_eq!(runs.unwrap()[0].outcome, "pass");
    let fresh = runner.list(&runner_config, root_a).unwrap();
    assert_eq!(fresh.tests, [id_a]);
    assert_ne!(fresh.rows, first.rows);
    assert_ne!(fresh.rows.iter().find(|row| row.name == root_a).unwrap().hash,
        first.rows.iter().find(|row| row.name == root_a).unwrap().hash);
    assert_eq!(calls(), (2, 2));
    assert_eq!(builds(), 2);
}

const RESTORED_ROOT: &str = "app/Tests/ATests/A.swift";
const RESTORED_ID: &str = "r:app/Tests/ATests/A.swift::ATests.ATests/testA";

fn after_restoring_file(check: impl FnOnce(&Swift<'_>, &TestCase, &RunnerConfig, &dyn Fn() -> (usize, usize))) {
    let tmp = tempfile::tempdir().unwrap();
    let top = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
    let root = RESTORED_ROOT;
    let tracked = tree(&top, &[("app/Package.swift", "package\n"), (root, "test A\n")]);
    let described = r#"{"dependencies": [], "products": [], "targets": [
        {"c99name": "ATests", "name": "ATests", "path": "Tests/ATests", "sources": ["A.swift"], "type": "test"}]}"#;
    let dumped = r#"{"dependencies": [], "products": [], "targets": [
        {"name": "ATests", "type": "test", "path": "Tests/ATests", "exclude": [], "dependencies": []}]}"#;
    let (program, log) = driver(&top, &[Answer { root: "app", described: Some(described.into()), dumped: Some(dumped.into()) }],
        "ATests.ATests/testA\n",
        "if [ ! -f ../fake-swift/changed ]; then echo changed > Tests/ATests/A.swift; touch ../fake-swift/changed; fi\necho \"Test Case '-[ATests.ATests testA]' passed (0.001 seconds).\"\nexit 0\n");
    let (runner_config, jin) = config(&["app"], &program);
    let state = top.join("state");
    let evaluator = Evaluator::new(&top).excluding(state.clone()).set_up().unwrap();
    let ctx = Execution { config: &jin, tracked: &tracked, evaluator: &evaluator, state: &state, tracer: &Procio, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
    let ting = CountingTing::default();
    tracer_fake::settle(&top, Some(state.as_path()));
    let runner = Swift::new(ctx, Some(&ting));
    let id = RESTORED_ID;
    assert_eq!(runner.list(&runner_config, root).unwrap().tests, [id]);
    let case = TestCase::parse(id, &runner_config).unwrap();
    let builds = || fs::read_to_string(&log).unwrap().lines().filter(|line| line.contains(" build --build-tests")).count();
    let calls = || (
        fs::read_to_string(&log).unwrap().lines().filter(|line| line.contains(" test list")).count(),
        ting.calls.load(Ordering::SeqCst),
    );
    assert_eq!(calls(), (1, 1));
    assert!(matches!(runner.run_file(&[&case]), Err(RunError { ending: Ending::Pending { unkept: Some(cjin_runner::Unkept::Changed(_)), .. }, .. })));
    assert_eq!(builds(), 1);
    fs::write(top.join(root), "test A\n").unwrap();
    ctx.evaluator.forget();
    tracer_fake::settle(&top, Some(state.as_path()));
    check(&runner, &case, &runner_config, &calls);
    assert_eq!(builds(), 2);
}

#[test]
fn a_changed_file_during_a_run_is_built_again_for_the_next_run() {
    after_restoring_file(|runner, case, _, _| {
        let runs = runner.run_file(&[case]).unwrap();
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].outcome, "pass");
    });
}

#[test]
fn a_changed_file_during_a_run_is_listed_afresh() {
    after_restoring_file(|runner, _, config, calls| {
        assert_eq!(runner.list(config, RESTORED_ROOT).unwrap().tests, [RESTORED_ID]);
        assert_eq!(calls(), (2, 2));
    });
}

#[test]
fn one_swift_instance_lists_afresh_when_another_targets_file_changes() {
    let tmp = tempfile::tempdir().unwrap();
    let top = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
    let root_a = "app/Tests/ATests/A.swift";
    let root_b = "app/Tests/BTests/B.swift";
    let tracked = tree(&top, &[("app/Package.swift", "package\n"), (root_a, "test A\n"), (root_b, "test B\n")]);
    let described = r#"{"dependencies": [], "products": [], "targets": [
        {"c99name": "ATests", "name": "ATests", "path": "Tests/ATests", "sources": ["A.swift"], "type": "test"},
        {"c99name": "BTests", "name": "BTests", "path": "Tests/BTests", "sources": ["B.swift"], "type": "test"}]}"#;
    let dumped = r#"{"dependencies": [], "products": [], "targets": [
        {"name": "ATests", "type": "test", "path": "Tests/ATests", "exclude": [], "dependencies": []},
        {"name": "BTests", "type": "test", "path": "Tests/BTests", "exclude": [], "dependencies": []}]}"#;
    let (program, log) = driver(&top, &[Answer { root: "app", described: Some(described.into()), dumped: Some(dumped.into()) }],
        "ATests.ATests/testA\nBTests.BTests/testB\n", "");
    let (runner_config, jin) = config(&["app"], &program);
    let state = top.join("state");
    let evaluator = Evaluator::new(&top).excluding(state.clone()).set_up().unwrap();
    let ctx = Execution { config: &jin, tracked: &tracked, evaluator: &evaluator, state: &state, tracer: &Procio, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
    let ting = CountingTing::default();
    tracer_fake::settle(&top, Some(state.as_path()));
    let runner = Swift::new(ctx, Some(&ting));
    let calls = |command: &str| fs::read_to_string(&log).unwrap().lines().filter(|line| line.contains(command)).count();
    let first = runner.list(&runner_config, root_a).unwrap();
    assert_eq!(first.tests, ["r:app/Tests/ATests/A.swift::ATests.ATests/testA"]);
    assert!(!first.rows.iter().any(|row| row.name == root_b));
    assert_eq!((calls(" test list"), ting.calls.load(Ordering::SeqCst)), (1, 1));

    fs::write(top.join(root_b), "changed test B\n").unwrap();
    ctx.evaluator.forget();
    tracer_fake::settle(&top, Some(state.as_path()));
    let second = runner.list(&runner_config, root_b).unwrap();
    assert_eq!(second.tests, ["r:app/Tests/BTests/B.swift::BTests.BTests/testB"]);
    assert!(!second.rows.iter().any(|row| row.name == root_a));
    assert_eq!((calls(" test list"), ting.calls.load(Ordering::SeqCst)), (2, 2));
    assert_eq!(calls(" dump-package"), 2);

    fs::write(top.join("app/Package.swift"), "changed package\n").unwrap();
    ctx.evaluator.forget();
    tracer_fake::settle(&top, Some(state.as_path()));
    assert_eq!(runner.list(&runner_config, root_a).unwrap().tests, ["r:app/Tests/ATests/A.swift::ATests.ATests/testA"]);
    assert_eq!((calls(" test list"), ting.calls.load(Ordering::SeqCst)), (3, 3));
    assert_eq!(calls(" dump-package"), 3);
}
