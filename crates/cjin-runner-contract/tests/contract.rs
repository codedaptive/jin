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
use cjin_runner::{RunError, Runner, TestRun};
use cjin_tracer::Traced;
use cjin_tracer_procio::Procio;
use fixture::{config, fixture};

/// Keep the process diagnosis and duration even if the framework printed a passing summary.
fn assert_passed(result: &TestRun) {
    assert_eq!(result.outcome, "pass", "{} ({} ms)\n{}", result.why, result.duration_ms, result.output);
}

fn same_answer_between_other_calls(runner: &dyn Runner, asked: (&TestCase, &str), between: &[(&TestCase, &str)]) -> Option<bool> {
    let first = runner.builds_from(asked.0, asked.1);
    for (case, file) in between {
        runner.builds_from(case, file);
    }
    let again = runner.builds_from(asked.0, asked.1);
    assert_eq!(first, again, "{}: {}", asked.0.id, asked.1);
    first
}

#[test]
fn fake_answers_one_target_and_file_the_same_between_other_calls() {
    let config = config("pytest");
    let built_from = [
        (("sample/test_a.py".into(), "sample/a.py".into()), true),
        (("sample/test_a.py".into(), "sample/b.py".into()), false),
        (("sample/test_b.py".into(), "sample/a.py".into()), false),
    ].into();
    let runner = runner_fake::Fake { built_from, ..Default::default() };
    let case = |id: &str| TestCase::parse(id, &config.runners[0]).unwrap();
    let (first, other, same_file) = (case("r:sample/test_a.py::one"), case("r:sample/test_b.py::two"), case("r:sample/test_a.py::three"));
    let answer = same_answer_between_other_calls(&runner, (&first, "sample/a.py"), &[
        (&other, "sample/a.py"), (&first, "sample/b.py"), (&same_file, "sample/a.py"),
    ]);
    assert_eq!(answer, Some(true));
    assert_eq!(runner.builds_from(&same_file, "sample/a.py"), Some(true));
    assert_eq!(runner.builds_from(&other, "sample/a.py"), Some(false));
}

fn check(runner: &dyn Runner, config: &RunnerConfig, id: &str, extra: &[&str], ignored: &[&str], row: &Row) -> TestRun {
    let found = runner.list(&crate::listing_call(config, "sample")).unwrap();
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

const UNSEEN: &str = "reader (NotInjected)";
const LOST: &str = "child (ReadLost)";
const START: &str = "tracer (TracerCannotStart)";

fn unseen(cause: &str) -> Traced {
    Traced { unseen: vec![cause.into()], ..Default::default() }
}

fn assert_fault_note(notes: &[String], id: &str, cause: &str) {
    if cause == START {
        assert!(notes.iter().any(|note| note == &format!("r: tracer could not start: the tracer did not start; ran untraced, results cover every tracked file: {id}")), "{notes:?}");
    } else {
        assert!(notes.iter().any(|note| note.contains(id) && note.contains(cause)), "{notes:?}");
    }
}

fn assert_unknown(result: Result<TestRun, RunError>, id: &str) {
    assert!(matches!(&result, Err(RunError::Unknown { message, .. }) if message.contains(id)), "{id}: {result:?}");
}

fn check_fault(runner: &dyn Runner, config: &RunnerConfig, id: &str, cause: &str) {
    let result = runner.run(&TestCase::parse(id, config).unwrap());
    match (cause, result) {
        (LOST | UNSEEN | START, result) if config.kind == "pytest" => assert_unknown(result, id),
        (LOST | UNSEEN | START, Ok(run)) => assert_eq!(run.outcome, "error", "{id}: {cause}"),
        (_, other) => panic!("{id} reported {other:?} for {cause}"),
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

fn listing_call<'a>(runner: &'a cjin_cases::RunnerConfig, root: &'a str) -> cjin_runner::ListingCall<'a> {
    cjin_runner::ListingCall {
        runner,
        root,
        end: std::time::Instant::now() + std::time::Duration::from_secs(3600),
    }
}
