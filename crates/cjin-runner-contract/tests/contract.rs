// codechi:test rit
#[cfg(unix)]
mod stored_file;
mod grouped;
mod versions;
mod faults_left;
mod cargo;
#[path = "../../cjin-execution/tests/support/legacy_watcher.rs"]
mod legacy_watcher;
mod listing_names;
mod python;
#[cfg(unix)]
mod swift;
#[path = "python/fixture.rs"]
mod fixture;
use cjin_cases::{JinConfig, RunnerConfig, TestCase};
use cjin_evaluator::Evaluator;
use cjin_execution::Execution;
use cjin_rows::{Row, DECL};
use cjin_runner::{Ending, RunError, Runner, TestRun};
use cjin_tracer::Traced;
use cjin_tracer_procio::Procio;
use fixture::{config, fixture};

fn assert_passed(result: &TestRun) {
    assert_eq!(result.outcome, "pass", "{} ({:?} ms)\n{}", result.why, result.duration_ms, result.output);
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
        Err(RunError { ending: Ending::Gone { message }, .. }) => {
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
    assert!(notes.iter().any(|note| note.contains(id) && note.contains(cause)), "{notes:?}");
}

fn assert_unknown(result: Result<TestRun, RunError>, id: &str) {
    assert!(matches!(&result, Err(RunError { ending: Ending::Unknown { message, .. }, .. }) if message.contains(id)), "{id}: {result:?}");
}

fn check_fault(runner: &dyn Runner, config: &RunnerConfig, id: &str, cause: &str) {
    let result = runner.run(&TestCase::parse(id, config).unwrap());
    match (cause, result) {
        (LOST | UNSEEN | START, result) if config.kind == "pytest" => assert_unknown(result, id),
        (LOST | UNSEEN | START, Ok(run)) => assert_eq!(run.outcome, "error", "{id}: {cause}"),
        (_, other) => panic!("{id} reported {other:?} for {cause}"),
    }
}

#[cfg(unix)]
#[test]
fn stored_file_of_starts_no_program() {
    use std::{env, fs, os::unix::fs::PermissionsExt, path::Path, process::Command};

    if let Some(driver) = env::var_os("JIN_STORED_FILE_DRIVER") {
        return stored_file::check(Path::new(&driver));
    }
    let tmp = tempfile::tempdir().unwrap();
    let driver = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent)
        .unwrap().join("driver");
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
fn fake_uncollected_builds_from() {
    let runner = runner_fake::Fake::default();
    assert_eq!(Runner::uncollected_builds_from(&runner, "sample", "sample/test.rs", "sample/src.rs"), cjin_runner::UncollectedBuild::Alone);
}

#[test]
fn fake_tool_versions_follow_a_run() {
    let config = &config("pytest").runners[0];
    let case = TestCase::parse(python::ID, config).unwrap();
    for (versions, expected) in [
        (Some(vec![("tool".into(), "1.2.3".into())]), Some(&[("tool", "1.2.3")][..])),
        (None, None),
    ] {
        let clock = std::time::Instant::now();
        let result = TestRun {
            build_records: Default::default(),
            started: std::time::SystemTime::UNIX_EPOCH, started_monotonic: clock,
            ended_at: std::time::SystemTime::UNIX_EPOCH, ended_monotonic: clock,
            evidence: Default::default(),
            reason: None, input_gap: 0, leftovers: vec![], outcome: "pass".into(), why: String::new(),
            output: String::new(), duration_ms: Some(0), file_duration_ms: None, rows: vec![], group: None, untracked: vec![], fault: None,
        };
        let runner = runner_fake::Fake {
            versions, results: [(case.id.clone(), Ok(result))].into(),
            permit: Some(std::sync::Arc::new(cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed))),
            ..Default::default()
        };
        let run = versions::check_versions(
            &runner, config, std::path::Path::new("sample"), || runner.run(&case).unwrap(), expected,
        );
        assert_passed(&run);
    }
}

#[test]
fn faults_left_drains_each_recorded_bound_fault_once() {
    let runner = runner_fake::Fake::default();
    runner.list(&config("pytest").runners[0], "sample").unwrap();
    faults_left::check(&runner, None);
    let bound = std::time::Instant::now();
    let met = bound + std::time::Duration::from_millis(5);
    runner.bound_faults.record("sample", cjin_runner::MetFault::new("tool", "tool list", "not installed", "tool-missing", met));
    faults_left::check(&runner, Some(("tool-missing", bound, std::time::Instant::now() + std::time::Duration::from_millis(5))));
    #[cfg(unix)]
    fixture("swift", &[], |ctx| {
        let runner = cjin_runner_swift::Swift::new(ctx, None);
        assert!(runner.tool_versions(&ctx.config.runners[0], std::path::Path::new("sample")).is_none());
        faults_left::check(&runner, None);
    });
}

#[test]
fn fake_lists_and_runs_one_case() {
    let config = config("pytest");
    let row = Row::new(DECL, "platform", cjin_evaluator::platform());
    let clock = std::time::Instant::now();
    let result = TestRun {
        build_records: Default::default(),
        started: std::time::SystemTime::UNIX_EPOCH, started_monotonic: clock,
        ended_at: std::time::SystemTime::UNIX_EPOCH, ended_monotonic: clock,
        evidence: Default::default(),
        reason: None, input_gap: 0,
        leftovers: vec![],
        outcome: "pass".into(),
        why: String::new(),
        output: String::new(),
        duration_ms: Some(10), file_duration_ms: None,
        rows: vec![row.clone()],
        group: None,
        untracked: Vec::new(), fault: None,
    };
    let id = python::ID;
    let runner = runner_fake::Fake { rows: vec![row.clone()], results: [(id.into(), Ok(result))].into(), permit: Some(std::sync::Arc::new(cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed))), ..Default::default() };
    check(&runner, &config.runners[0], id, &[], &[], &row);
}
