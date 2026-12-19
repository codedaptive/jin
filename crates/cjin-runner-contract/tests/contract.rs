// codechi:test rit
mod stored_file;
mod grouped;
mod cargo;
mod python;
mod swift;
#[path = "python/fixture.rs"]
mod fixture;
use cjin_cases::{JinConfig, RunnerConfig, TestCase};
use cjin_evaluator::Evaluator;
use cjin_execution::Execution;
use cjin_rows::{Row, DECL};
use cjin_runner::{Met, RunError, Runner, TestRun, UnseenProgram};
use procio::{Unseen, UnseenWhy};
use cjin_tracer::Traced;
use cjin_tracer_procio::Procio;
use fixture::{config, fixture};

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
        Err(RunError::Gone { message }) => {
            assert!(message.contains(&unknown.id), "{message}");
        }
        Err(other) => panic!("{other:?}"),
        Ok(r) => panic!("unknown test accepted: {r:?}"),
    }
    result
}

type Cause = (&'static str, UnseenWhy);
const UNSEEN: Cause = ("reader", UnseenWhy::NotInjected);
const LOST: Cause = ("child", UnseenWhy::ReadLost);
const START: Cause = ("tracer", UnseenWhy::TracerCannotStart);

fn unseen((program, why): Cause) -> Traced {
    Traced { unseen: vec![Unseen { program: program.into(), why }], ..Default::default() }
}

fn assert_running(programs: &[UnseenProgram], id: &str, (program, reason): Cause) {
    assert!(programs.contains(&UnseenProgram {
        program: program.into(), reason, met: Met::Running { test: id.into() },
    }), "{programs:?}");
}

fn assert_fault_note(notes: &[String], id: &str, cause: &str) {
    assert!(notes.iter().any(|note| note.contains(id) && note.contains(cause)), "{notes:?}");
}

fn assert_unknown(result: Result<TestRun, RunError>, id: &str) {
    assert!(matches!(&result, Err(RunError::Unknown { message, .. }) if message.contains(id)), "{id}: {result:?}");
}

fn check_fault(runner: &dyn Runner, config: &RunnerConfig, id: &str, cause: Cause) {
    let result = runner.run(&TestCase::parse(id, config).unwrap());
    match (cause.clone(), result) {
        (LOST | UNSEEN | START, result) if config.kind == "pytest" => assert_unknown(result, id),
        (LOST | UNSEEN | START, Ok(run)) => assert_eq!(run.outcome, "error", "{id}: {cause:?}"),
        (_, other) => panic!("{id} reported {other:?} for {cause:?}"),
    }
}

#[test]
fn stored_file_of_starts_no_program() {
    use std::{env, fs, os::unix::fs::PermissionsExt, path::Path, process::Command};

    if let Some(driver) = env::var_os("JIN_STORED_FILE_DRIVER") {
        return stored_file::check(Path::new(&driver));
    }
    let tmp = tempfile::tempdir().unwrap();
    let driver = tmp.path().canonicalize().unwrap().join("driver");
    fs::write(&driver, "#!/bin/sh\n: > \"$0.started\"\n").unwrap();
    fs::set_permissions(&driver, fs::Permissions::from_mode(0o700)).unwrap();
    let output = Command::new(env::current_exe().unwrap())
        .args(["--exact", "stored_file_of_starts_no_program"])
        .env("CARGO", &driver)
        .env("JIN_STORED_FILE_DRIVER", &driver)
        .output().unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"), "{output:?}");
    assert!(!driver.with_extension("started").exists());
}

#[test]
fn fake_lists_and_runs_one_case() {
    let config = config("pytest");
    let row = Row::new(DECL, "platform", cjin_evaluator::platform());
    let result = TestRun {
        reason: None, input_gap: 0,
        leftovers: vec![],
        outcome: "pass".into(),
        why: String::new(),
        output: String::new(),
        duration_ms: 10,
        rows: vec![row.clone()],
        group: None,
        untracked: Vec::new(),
    };
    let id = python::ID;
    let mut runner = runner_fake::Fake { rows: vec![row.clone()], results: [(id.into(), Ok(result))].into(), ..Default::default() };
    check(&runner, &config.runners[0], id, &[], &[], &row);
}
