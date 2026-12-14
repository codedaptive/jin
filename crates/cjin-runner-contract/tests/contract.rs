//! The same selection and refusal rules for real programs and stand-ins.
mod cargo;
mod python;
use cjin_cases::{JinConfig, RunnerConfig, TestCase};
use cjin_evaluator::Evaluator;
use cjin_execution::Execution;
use cjin_rows::{Row, DECL};
use cjin_runner::{Runner, TestRun};
use cjin_tracer::Traced;
use cjin_tracer_procio::Procio;

fn config(kind: &str) -> JinConfig {
    let program = (kind == "pytest").then(|| python::PYTHON.to_owned());
    let runner = RunnerConfig { name: "r".into(), kind: kind.into(), roots: vec!["sample".into()], program };
    JinConfig { runners: vec![runner], ..Default::default() }
}

fn fixture(kind: &str, tracked: &[&str], check: impl FnOnce(Execution)) {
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

fn check(runner: &dyn Runner, config: &RunnerConfig, id: &str, extra: &[&str], ignored: &[&str], row: &Row) -> TestRun {
    let found = runner.list(config, "sample").unwrap();
    assert_eq!(found.tests, [id].into_iter().chain(extra.iter().copied()).collect::<Vec<_>>());
    assert_eq!(found.ignored, ignored);
    assert!(found.rows.contains(row), "{:?}", found.rows);
    let case = TestCase::parse(id, config).unwrap();
    let result = runner.run(&case).unwrap();
    assert_eq!(result.refused, None, "{}", result.output);
    assert_eq!(result.outcome, "pass", "{} {}", result.why, result.output);
    assert!(result.rows.contains(row), "{:?}", result.rows);
    let unknown = TestCase::parse(&format!("{id}_missing"), config).unwrap();
    match runner.run(&unknown) {
        Err(e) => assert!(e.contains(&unknown.id), "{e}"),
        Ok(r) => panic!("unknown test accepted: {} {} {:?}", r.why, r.output, r.refused),
    }
    result
}

const UNSEEN: &str = "reader (Protected)";
fn unseen() -> Traced {
    Traced { unseen: vec![UNSEEN.into()], ..Default::default() }
}

fn check_refusal(runner: &dyn Runner, config: &RunnerConfig, id: &str) {
    let result = runner.run(&TestCase::parse(id, config).unwrap()).unwrap();
    assert!(result.refused.unwrap().contains(UNSEEN));
}

#[test]
fn fake_lists_and_runs_one_case() {
    let config = config("pytest");
    let row = Row::new(DECL, "platform", cjin_evaluator::platform());
    let result = TestRun {
        imports: vec![],
        outcome: "pass".into(),
        why: String::new(),
        output: String::new(),
        duration_ms: 10,
        rows: vec![row.clone()],
        refused: None,
        group: None,
    };
    let id = python::ID;
    let mut runner = runner_fake::Fake { rows: vec![row.clone()], results: [(id.into(), result)].into(), ..Default::default() };
    check(&runner, &config.runners[0], id, &[], &[], &row);
    runner.results.get_mut(id).unwrap().refused = Some(format!("the tracer could not see {UNSEEN}"));
    check_refusal(&runner, &config.runners[0], id);
}
