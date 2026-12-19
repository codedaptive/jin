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

static LINE: std::sync::Mutex<()> = std::sync::Mutex::new(());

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

const UNSEEN: &str = "reader (NotInjected)";
const LOST: &str = "child (ReadLost)";
const START: &str = "tracer (TracerCannotStart)";

fn unseen(cause: &str) -> Traced {
    Traced { unseen: vec![cause.into()], ..Default::default() }
}

fn check_fault(runner: &dyn Runner, config: &RunnerConfig, id: &str, cause: &str) {
    let _line = LINE.lock().unwrap_or_else(|e| e.into_inner());
    let result = runner.run(&TestCase::parse(id, config).unwrap());
    if cause == START {
        assert!(matches!(result, Err(RunError::Fatal(reason)) if reason.contains(START)));
        return;
    }
    if config.kind == "pytest" {
        assert!(matches!(&result, Err(RunError::Unknown { message, .. }) if message.contains(id)), "{result:?}");
    } else {
        assert!(matches!(&result, Ok(run) if run.outcome == "error"), "{result:?}");
    }
    let line = cjin_runner::take_tracer_fault_line().unwrap();
    assert!(line.contains(id) && line.contains(cause), "{line}");
    if config.kind == "pytest" {
        assert!(line.contains("cannot read pytest scans"), "{line}");
    }
}

fn check_refusal(runner: &dyn Runner, config: &RunnerConfig, id: &str) {
    let error = runner.run(&TestCase::parse(id, config).unwrap()).unwrap_err();
    assert!(matches!(error, RunError::Pending { message, tracer_fault: false, tree_changed: false, .. } if message.contains(UNSEEN)));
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
    };
    let id = python::ID;
    let mut runner = runner_fake::Fake { rows: vec![row.clone()], results: [(id.into(), Ok(result))].into(), ..Default::default() };
    check(&runner, &config.runners[0], id, &[], &[], &row);
    runner.results.insert(id.into(), Err(RunError::Pending {
        message: format!("{id}: the tracer could not see {UNSEEN}"), fault: Some(UNSEEN.into()), tracer_fault: false, tree_changed: false, retry_on_change: None,
        reads: Vec::new(),
    }));
    check_refusal(&runner, &config.runners[0], id);
    let lost = RunError::Pending { reads: Vec::new(), message: format!("{id}: {LOST}"), fault: Some(LOST.into()), tracer_fault: true, tree_changed: false, retry_on_change: None };
    for (cause, error) in [(LOST, lost), (START, RunError::Fatal(START.into()))] {
        runner.results.insert(id.into(), Err(error));
        let error = runner.run(&TestCase::parse(id, &config.runners[0]).unwrap()).unwrap_err();
        match (cause, error) {
            (START, RunError::Fatal(reason)) => assert!(reason.contains(START)),
            (LOST, RunError::Pending { message, tracer_fault: true, tree_changed: false, .. }) => {
                assert!(message.contains(id) && message.contains(LOST), "{message}");
            }
            (_, other) => panic!("{id} reported {other:?} for {cause}"),
        }
    }
}
