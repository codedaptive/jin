// codechi:test rit
//! The same selection and refusal rules for real programs and stand-ins.
mod grouped;
mod holder_of_all;
mod cargo;
mod python;
mod swift;
use cjin_cases::{JinConfig, RunnerConfig, TestCase};
use cjin_evaluator::Evaluator;
use cjin_execution::Execution;
use cjin_rows::{Row, DECL};
use cjin_runner::{RunError, Runner, TestRun};
use cjin_tracer::Traced;
use cjin_tracer_procio::Procio;

fn config(kind: &str) -> JinConfig {
    let program = (kind == "pytest").then(|| python::PYTHON.to_owned());
    let runner = RunnerConfig { name: "r".into(), kind: kind.into(), roots: vec!["sample".into()], program };
    JinConfig { runners: vec![runner], ..Default::default() }
}

fn fixture(kind: &str, tracked: &[&str], check: impl FnOnce(Execution)) {
    // Each pytest fixture starts with an empty checked-hash cache. Keep concurrent
    // cold starts from consuming a node's deadline before its interpreter exits.
    static PYTEST: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _cold_start = (kind == "pytest").then(|| PYTEST.lock().unwrap_or_else(|e| e.into_inner()));
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    std::fs::create_dir(top.join("sample")).unwrap();
    let state = top.join("state");
    let evaluator = Evaluator::new(&top).excluding(state.clone());
    check(Execution {
        config: &config(kind),
        tracked: &tracked.iter().map(|path| path.to_string()).collect(),
        evaluator: &evaluator,
        state: &state,
        tracer: &Procio,
        tools: None,
        events: None,
    });
}

/// Keep the process diagnosis and duration even if the framework printed a passing summary.
fn assert_passed(result: &TestRun) {
    assert_eq!(result.outcome, "pass", "{} ({} ms)\n{}", result.why, result.duration_ms, result.output);
}

fn check(runner: &dyn Runner, config: &RunnerConfig, id: &str, extra: &[&str], ignored: &[&str], row: &Row) -> TestRun {
    let found = runner.list(config, "sample").unwrap();
    assert_eq!(found.tests, [id].into_iter().chain(extra.iter().copied()).collect::<Vec<_>>());
    assert_eq!(found.ignored, ignored);
    assert!(found.rows.contains(row), "{:?}", found.rows);
    let case = TestCase::parse(id, config).unwrap();
    let result = runner.run(&case).unwrap();
    assert_passed(&result);
    let built = result.group.as_ref().map(|(_, _, members)| members.as_slice()).unwrap_or_default();
    assert!(result.rows.contains(row) || built.contains(row), "{:?} {built:?}", result.rows);
    let unknown = TestCase::parse(&format!("{id}_missing"), config).unwrap();
    match runner.run(&unknown) {
        Err(RunError::Pending { message, fault: None, tracer_fault: false, tree_changed: false, .. }) => {
            assert!(message.contains(&unknown.id), "{message}");
        }
        Err(other) => panic!("{other:?}"),
        Ok(r) => panic!("unknown test accepted: {r:?}"),
    }
    result
}

const UNSEEN: &str = "reader (Protected)";
const LOST: &str = "child (ReadLost)";
const START: &str = "tracer (TracerCannotStart)";

fn unseen(cause: &str) -> Traced {
    Traced { unseen: vec![cause.into()], ..Default::default() }
}

/// Every runner keeps lost records local and stops on a tracer startup failure.
fn check_fault(runner: &dyn Runner, config: &RunnerConfig, id: &str, cause: &str) {
    let error = runner.run(&TestCase::parse(id, config).unwrap()).unwrap_err();
    match (cause, error) {
        (START, RunError::Fatal(reason)) => assert!(reason.contains(START)),
        (LOST, RunError::Pending { message, tracer_fault: true, tree_changed: false, .. }) => {
            assert!(message.contains(id) && message.contains(LOST), "{message}");
        }
        (_, other) => panic!("{id} reported {other:?} for {cause}"),
    }
}

fn check_refusal(runner: &dyn Runner, config: &RunnerConfig, id: &str) {
    let error = runner.run(&TestCase::parse(id, config).unwrap()).unwrap_err();
    assert!(matches!(error, RunError::Pending { message, tracer_fault: false, tree_changed: false, .. } if message.contains(UNSEEN)));
}

#[test]
fn fake_lists_and_runs_one_case() {
    let config = config("pytest");
    let row = Row::new(DECL, "platform", cjin_evaluator::platform());
    let result = TestRun {
        input_gap: 0,
        leftovers: vec![],
        outcome: "pass".into(),
        why: String::new(),
        output: String::new(),
        duration_ms: 10,
        rows: vec![row.clone()],
        group: None,
    };
    let id = python::ID;
    let mut runner = runner_fake::Fake { rows: vec![row.clone()], results: [(id.into(), Ok(result))].into(), ..Default::default() };
    check(&runner, &config.runners[0], id, &[], &[], &row);
    runner.results.insert(id.into(), Err(RunError::Pending {
        message: format!("{id}: the tracer could not see {UNSEEN}"), fault: Some(UNSEEN.into()), tracer_fault: false, tree_changed: false, retry_on_change: None,
    }));
    check_refusal(&runner, &config.runners[0], id);
    let lost = RunError::Pending { message: format!("{id}: {LOST}"), fault: Some(LOST.into()), tracer_fault: true, tree_changed: false, retry_on_change: None };
    for (cause, error) in [(LOST, lost), (START, RunError::Fatal(START.into()))] {
        runner.results.insert(id.into(), Err(error));
        check_fault(&runner, &config.runners[0], id, cause);
    }
}
