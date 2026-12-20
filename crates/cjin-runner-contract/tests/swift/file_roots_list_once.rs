// codechi:test rit
use super::fake::{config, driver, tree, Answer};
use super::*;
use cjin_ting::{Passage, Reach, TestFile, Ting, TingError};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Default)]
struct CountingTing {
    calls: AtomicUsize,
}

impl Ting for CountingTing {
    fn test_files(&self) -> Result<Vec<TestFile>, TingError> { unreachable!() }
    fn reach(&self, _: &[String]) -> Result<Reach, TingError> { unreachable!() }
    fn passage(&self, _: &str, _: &[String]) -> Result<Passage, TingError> { unreachable!() }

    fn declared_all(&self, names: &[String], _: &str) -> Result<BTreeMap<String, Vec<Declaration>>, TingError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Ok(names.iter().map(|name| {
            let file = match name.as_str() {
                "testA" => Some("app/Tests/ATests/A.swift"),
                "testB" => Some("app/Tests/ATests/B.swift"),
                "testC" => Some("app/Tests/ATests/C.swift"),
                _ => None,
            };
            let declarations = file.into_iter().map(|path| Declaration {
                path: path.into(), qualified: format!("ATests::{name}"),
            }).collect();
            (name.clone(), declarations)
        }).collect())
    }
}

#[test]
fn one_swift_instance_lists_file_roots_of_one_target_once() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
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
    let evaluator = Evaluator::new(&top).excluding(state.clone());
    let ctx = Execution { config: &jin, tracked: &tracked, evaluator: &evaluator, state: &state, tracer: &Procio, tools: None, events: None };
    let ting = CountingTing::default();
    let runner = Swift::new(ctx, Some(&ting), 1);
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
    let calls = fs::read_to_string(&log).unwrap();
    assert_eq!((calls.lines().filter(|line| line.contains(" test list")).count(), ting.calls.load(Ordering::SeqCst)), (1, 1));

    fs::write(top.join(root_a), "changed test A\n").unwrap();
    ctx.evaluator.forget();
    assert_eq!(runner.list(&runner_config, root_a).unwrap().rows, first.rows);
    let lists = || fs::read_to_string(&log).unwrap().lines().filter(|line| line.contains(" test list")).count();
    assert_eq!(lists(), 1);

    let case = TestCase::parse(id_a, &runner_config).unwrap();
    assert!(matches!(runner.run_file(&[&case]), Err(RunError::Pending { tree_changed: true, .. })));
    let fresh = runner.list(&runner_config, root_a).unwrap();
    assert_ne!(fresh.rows, first.rows);
    assert_ne!(fresh.rows.iter().find(|row| row.name == root_a).unwrap().hash,
        first.rows.iter().find(|row| row.name == root_a).unwrap().hash);
    assert_eq!((lists(), ting.calls.load(Ordering::SeqCst)), (2, 1));
}
