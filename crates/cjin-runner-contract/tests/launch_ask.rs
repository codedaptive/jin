// codechi:test zit
use cjin_cases::{JinConfig, RunnerConfig, TestCase, TestKind};
use cjin_runner::{Allowance, Budget, Ending, Permit, RunError, Runner, StopKind, TestRun};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

struct ScriptedBudget {
    accepted: bool,
    asks: AtomicUsize,
}

impl Budget for ScriptedBudget {
    fn fits(&self, _: Duration) -> bool {
        self.asks.fetch_add(1, Ordering::SeqCst);
        self.accepted
    }
    fn spend(&self) {}
}

fn passed_over<T>(result: &Result<T, RunError>) -> bool {
    matches!(result, Err(RunError { ending: Ending::NeverStarted { stop: StopKind::PassedOver, .. }, faults, .. }) if faults.is_empty())
}

#[cfg(unix)]
#[path = "swift/fake.rs"]
mod fake;

#[test]
fn fake_run_file_asks_once() {
    let case = TestCase { id: "p:test.py::test_a".into(), runner: "p".into(),
        kind: TestKind::Pytest { node: "test.py::test_a".into() } };
    let run = TestRun { reason: None, input_gap: 0, outcome: "pass".into(), why: String::new(),
        output: String::new(), duration_ms: 1, leftovers: vec![], rows: vec![], group: None, untracked: vec![], fault: None };
    static YES: ScriptedBudget = ScriptedBudget { accepted: true, asks: AtomicUsize::new(0) };
    static NO: ScriptedBudget = ScriptedBudget { accepted: false, asks: AtomicUsize::new(0) };
    for budget in [&YES, &NO] {
        budget.asks.store(0, Ordering::SeqCst);
        let permit = Arc::new(Allowance::new(budget, &cjin_runner::ChecksPassed));
        let runner = runner_fake::Fake { results: [(case.id.clone(), Ok(run.clone()))].into(),
            permit: Some(permit.clone()), ..Default::default() };
        let result = runner.run_file(&[&case]);
        assert_eq!(budget.asks.load(Ordering::SeqCst), 1 + usize::from(!budget.accepted));
        assert_eq!(permit.count(), usize::from(budget.accepted));
        if budget.accepted {
            assert_eq!(result.unwrap()[0].outcome, "pass");
        } else {
            assert!(passed_over(&result), "{result:?}");
        }
    }
    let runner = runner_fake::Fake { results: [(case.id.clone(), Ok(run))].into(), ..Default::default() };
    assert!(matches!(runner.run_file(&[&case]), Err(RunError { ending: Ending::Fatal(message), .. }) if message.contains("permit")));
}

#[cfg(unix)]
#[test]
fn pytest_run_file_asks_before_starting_python() {
    use cjin_evaluator::Evaluator;
    use cjin_execution::Execution;
    use cjin_runner_pytest::Pytest;
    use std::{fs, os::unix::fs::PermissionsExt};
    for accepted in [false, true] {
        let tmp = tempfile::tempdir().unwrap();
        let top = tmp.path().canonicalize().unwrap();
        fs::create_dir_all(top.join("sample")).unwrap();
        fs::write(top.join("sample/test_a.py"), "def test_a(): pass\n").unwrap();
        let program = top.join("python");
        let marker = top.join("started");
        fs::write(&program, format!("#!/bin/sh\ntouch '{}'\n", marker.display())).unwrap();
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
        let config = RunnerConfig { name: "p".into(), kind: "pytest".into(), roots: vec!["sample".into()],
            program: Some(program.to_string_lossy().into_owned()) };
        let jin = JinConfig { runners: vec![config.clone()], ..Default::default() };
        let state = top.join("state");
        let evaluator = Evaluator::new(&top).excluding(state.clone());
        let tracked = ["sample/test_a.py".to_string()].into();
        let budget = ScriptedBudget { accepted, asks: AtomicUsize::new(0) };
        let permit = Allowance::new(&budget, &cjin_runner::ChecksPassed);
        let ctx = Execution { config: &jin, tracked: &tracked, evaluator: &evaluator, state: &state,
            tracer: &cjin_tracer_procio::Procio, tools: None, events: None, permit: &permit };
        let runner = Pytest::new(ctx);
        let case = TestCase::parse("p:sample/test_a.py::test_a", &config).unwrap();
        let result = runner.run_file(&[&case]);
        assert_eq!(budget.asks.load(Ordering::SeqCst), 1 + usize::from(!accepted));
        assert_eq!(marker.exists(), accepted);
        assert_eq!(permit.count(), usize::from(accepted));
        if !accepted {
            assert!(passed_over(&result), "{result:?}");
            assert!(fs::read_dir(&state).unwrap().all(|entry| entry.unwrap().path().extension().is_none_or(|ext| ext != "nodes")));
        }
    }
}

#[cfg(unix)]
#[test]
fn swift_run_file_asks_after_build_before_starting_test() {
    use cjin_evaluator::Evaluator;
    use cjin_execution::Execution;
    use cjin_runner_swift::Swift;
    use fake::{config, driver, tree, Answer};
    use std::fs;
    for (accepted, missing, broken, asks, test_started, count) in [
        (false, false, false, 2, false, 0),
        (true, false, false, 1, true, 1),
        (true, true, false, 1, false, 0),
        (true, false, true, 0, false, 0),
    ] {
        let tmp = tempfile::tempdir().unwrap();
        let top = tmp.path().canonicalize().unwrap();
        let tracked = tree(&top, &[("app/Package.swift", ""), ("app/Tests/ATests/T.swift", "")]);
        let (program, log) = driver(&top, &[Answer {
            root: "app",
            described: Some(r#"{"dependencies":[],"products":[],"targets":[{"c99name":"ATests","name":"ATests","path":"Tests/ATests","sources":["T.swift"],"target_dependencies":[],"type":"test"}]}"#.into()),
            dumped: Some(r#"{"dependencies":[],"products":[],"targets":[{"name":"ATests","type":"test","path":null,"exclude":[],"dependencies":[]}]}"#.into()),
        }], "", "");
        if broken { fs::write(top.join("fake-swift/build.sh"), "echo 'error: build failed' >&2; exit 1\n").unwrap(); }
        let (config, jin) = config(&["app"], &program);
        let state = top.join("state");
        let evaluator = Evaluator::new(&top).excluding(state.clone());
        let budget = ScriptedBudget { accepted, asks: AtomicUsize::new(0) };
        let permit = Allowance::new(&budget, &cjin_runner::ChecksPassed);
        let ctx = Execution { config: &jin, tracked: &tracked, evaluator: &evaluator, state: &state,
            tracer: &cjin_tracer_procio::Procio, tools: None, events: None, permit: &permit };
        let runner = Swift::new(ctx, None);
        let case = TestCase::parse("r:app/Tests/ATests/T.swift::ATests.ATests/testT", &config).unwrap();
        if !broken { runner.prepare(&[(case.clone(), vec![])]).unwrap(); }
        if missing { fs::remove_file(&program).unwrap(); }
        let result = runner.run_file(&[&case]);
        assert_eq!(budget.asks.load(Ordering::SeqCst), asks);
        let calls = fs::read_to_string(log).unwrap();
        let logged = calls.lines().any(|line| line.contains(" test --skip-build "));
        assert_eq!(logged, test_started);
        assert_eq!(permit.count(), count);
        if broken {
            assert!(calls.lines().any(|line| line.contains(" build --build-tests ")));
            let error = format!("{:?}", result.as_ref().unwrap_err());
            assert!(error.contains("build failed"), "{error}");
            assert!(!error.contains("tool-missing") && !passed_over(&result), "{error}");
        }
        else if !accepted { assert!(passed_over(&result), "{result:?}"); }
        else if missing {
            match result {
                Err(error @ RunError { ending: Ending::Fatal(_), .. }) => {
                    let message = error.fatal_line().unwrap_or_default();
                    assert!(message.lines().last().unwrap().starts_with("tool fault: tool-missing;"), "{message}");
                }
                other => panic!("expected a fatal tool fault, got {other:?}"),
            }
        }
    }
}
