use super::support::{check, TempDir};
use checks::{Check, Kind};
use receipts::Verdict;
use runners::{reproduce::reproduce_measure_and_versions_in, run_reach_and_versions, RunOptions, TestOutcome, Watch};
use std::fs;
use std::process::Command;
use std::time::Duration;

const FLAKY_TEST: &str = r#"import os
from pathlib import Path

def test_x():
    with open(os.environ['RUN_DIRS'], 'a') as f:
        f.write(os.getcwd() + '\n')
    counter = Path(os.environ['COUNTER'])
    n = int(counter.read_text()) + 1 if counter.exists() else 1
    counter.write_text(str(n))
    assert n > 1, f'run {n}'

def test_stable():
    with open(os.environ['STABLE'], 'a') as f:
        f.write('x')
"#;

fn pytest_check(dir: &TempDir) -> Option<Check> {
    if !Command::new("pytest").arg("--version").output().is_ok_and(|out| out.status.success()) {
        eprintln!("pytest --version cannot be run; skipping pytest zone test");
        return None;
    }
    let mut check = check(Kind::Test, Some("pytest"), &["pytest", "-v", "-p", "no:cacheprovider"]);
    check.env.insert("PYTHONDONTWRITEBYTECODE".into(), "1".into());
    check.env.insert("COUNTER".into(), dir.outside("counter").to_string_lossy().into_owned());
    check.env.insert("STABLE".into(), dir.outside("stable").to_string_lossy().into_owned());
    check.env.insert("RUN_DIRS".into(), dir.outside("run_dirs").to_string_lossy().into_owned());
    Some(check)
}

fn assert_no_rerun_log(dir: &TempDir) {
    assert!(fs::read_dir(dir.outside("scratch")).unwrap().all(|entry|
        !entry.unwrap().file_name().to_string_lossy().starts_with("rerun-failed-")));
}

#[test]
fn flaky_then_pass() {
    let dir = TempDir::new();
    let Some(check) = pytest_check(&dir) else { return };
    fs::write(dir.path("test_a.py"), FLAKY_TEST).unwrap();
    let result = dir.run(&check);
    assert_eq!(result.outcome.verdict, Verdict::Flaky, "{}", result.outcome.reason);
    assert!(result.outcome.reason.contains("test_a.py::test_x"), "{}", result.outcome.reason);
    assert_eq!(result.entries.len(), 2);
    for (name, flaky) in [("test_a.py::test_x", true), ("test_a.py::test_stable", false)] {
        let entries: Vec<_> = result.entries.iter().filter(|entry| entry.name == name).collect();
        assert_eq!(entries.len(), 1, "{name}");
        assert_eq!(entries[0].outcome, TestOutcome::Passed, "{name}");
        assert_eq!(entries[0].flaky, flaky, "{name}");
        if flaky {
            assert_eq!(entries[0].place, None);
            assert!(entries[0].message.as_deref().unwrap().contains("run 1"));
        }
    }
    assert_eq!(fs::read_to_string(dir.outside("counter")).unwrap(), "2");
    assert_eq!(fs::read_to_string(dir.outside("stable")).unwrap(), "x");
    let log = fs::read_to_string(dir.outside("output.log")).unwrap();
    assert!(log.contains("run 1"), "{log}");
    assert_eq!(log.matches("test session starts").count(), 2, "{log}");
    assert_no_rerun_log(&dir);
}

#[test]
fn named_run_does_not_rerun() {
    let dir = TempDir::new();
    let Some(check) = pytest_check(&dir) else { return };
    fs::write(dir.path("test_a.py"), FLAKY_TEST).unwrap();
    let options = RunOptions { names: vec!["test_a.py::test_x".into()], ..RunOptions::default() };
    let result = dir.run_with(&check, &options);
    assert_eq!(result.outcome.verdict, Verdict::Failed, "{}", result.outcome.reason);
    assert_eq!(result.entries.len(), 1);
    let entry = &result.entries[0];
    assert_eq!(entry.name, "test_a.py::test_x");
    assert_eq!(entry.outcome, TestOutcome::Failed);
    assert!(!entry.flaky);
    assert_eq!(fs::read_to_string(dir.outside("counter")).unwrap(), "1");
}

#[test]
fn reach_run_does_not_rerun() {
    let dir = TempDir::new();
    let Some(check) = pytest_check(&dir) else { return };
    fs::write(dir.path("test_a.py"), FLAKY_TEST).unwrap();
    let watch = Watch { tick: Duration::from_millis(100), ..Watch::default() };
    let (result, _) = run_reach_and_versions(
        &check, &["test_a.py".into()], &dir.path(""), &dir.outside("output.log"), &dir.outside("scratch"),
        &watch, &RunOptions::default(),
    ).expect("pytest can run a set of files");
    assert_eq!(result.outcome.verdict, Verdict::Failed, "{}", result.outcome.reason);
    let entries: Vec<_> = result.entries.iter().filter(|entry| entry.name == "test_a.py::test_x").collect();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].outcome, TestOutcome::Failed);
    assert!(!entries[0].flaky);
    assert_eq!(fs::read_to_string(dir.outside("counter")).unwrap(), "1");
}

#[test]
fn reproduce_reruns_failed_test() {
    let dir = TempDir::new();
    let Some(check) = pytest_check(&dir) else { return };
    fs::write(dir.path("test_a.py"), FLAKY_TEST).unwrap();
    for args in [
        &["add", "test_a.py"][..],
        &["-c", "user.name=t", "-c", "user.email=t@example.com", "commit", "-qm", "fixture"][..],
    ] {
        let output = Command::new("git").args(args).current_dir(dir.path("")).output().unwrap();
        assert!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
    }
    let output = Command::new("git").args(["rev-parse", "HEAD"]).current_dir(dir.path("")).output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let commit = String::from_utf8(output.stdout).unwrap();
    let watch = Watch { tick: Duration::from_millis(100), ..Watch::default() };
    let (result, _) = reproduce_measure_and_versions_in(
        &check, &[], &dir.path(""), commit.trim(), &dir.outside("output.log"), &dir.outside("scratch"), &watch,
        &dir.outside("cargo-home"),
    );
    assert_eq!(result.run.outcome.verdict, Verdict::Flaky, "{}", result.run.outcome.reason);
    assert!(result.run.outcome.reason.contains("test_a.py::test_x"), "{}", result.run.outcome.reason);
    let entries: Vec<_> = result.run.entries.iter().filter(|entry| entry.name == "test_a.py::test_x").collect();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].outcome, TestOutcome::Passed);
    assert!(entries[0].flaky);
    assert_eq!(fs::read_to_string(dir.outside("counter")).unwrap(), "2");
}

#[test]
fn sealed_run_reruns_in_copy_and_cleans_up() {
    let dir = TempDir::new();
    let Some(check) = pytest_check(&dir) else { return };
    fs::write(dir.path("test_a.py"), FLAKY_TEST).unwrap();
    let before: std::collections::BTreeSet<_> = fs::read_dir(dir.path("")).unwrap()
        .map(|entry| entry.unwrap().file_name()).collect();
    let options = RunOptions { sealed: true, ..RunOptions::default() };
    let result = dir.run_with(&check, &options);
    assert_eq!(result.outcome.verdict, Verdict::Flaky, "{}", result.outcome.reason);
    assert!(result.outcome.reason.contains("test_a.py::test_x"), "{}", result.outcome.reason);
    let entries: Vec<_> = result.entries.iter().filter(|entry| entry.name == "test_a.py::test_x").collect();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].outcome, TestOutcome::Passed);
    assert!(entries[0].flaky);
    assert_eq!(fs::read_to_string(dir.outside("counter")).unwrap(), "2");
    let dirs = fs::read_to_string(dir.outside("run_dirs")).unwrap();
    let dirs: Vec<_> = dirs.lines().collect();
    assert_eq!(dirs.len(), 2);
    assert_eq!(dirs[0], dirs[1]);
    assert_ne!(std::path::Path::new(dirs[0]), fs::canonicalize(dir.path("")).unwrap());
    assert!(!std::path::Path::new(dirs[0]).exists(), "sealed copy remains: {}", dirs[0]);
    let after: std::collections::BTreeSet<_> = fs::read_dir(dir.path("")).unwrap()
        .map(|entry| entry.unwrap().file_name()).collect();
    assert_eq!(after, before);
    assert_eq!(fs::read_to_string(dir.path("test_a.py")).unwrap(), FLAKY_TEST);
    assert_no_rerun_log(&dir);
}

#[test]
fn fails_twice() {
    let dir = TempDir::new();
    let Some(check) = pytest_check(&dir) else { return };
    fs::write(dir.path("test_a.py"), r#"import os
from pathlib import Path

def test_x():
    counter = Path(os.environ['COUNTER'])
    n = int(counter.read_text()) + 1 if counter.exists() else 1
    counter.write_text(str(n))
    assert False, f'run {n}'
"#).unwrap();
    let result = dir.run(&check);
    assert_eq!(result.outcome.verdict, Verdict::Failed, "{}", result.outcome.reason);
    assert_eq!(result.entries.len(), 1);
    let entry = &result.entries[0];
    assert_eq!(entry.name, "test_a.py::test_x");
    assert_eq!(entry.outcome, TestOutcome::Failed);
    assert!(!entry.flaky);
    let message = entry.message.as_deref().unwrap();
    assert!(message.contains("run 2"), "{message}");
    assert!(!message.contains("run 1"), "{message}");
    assert_eq!(fs::read_to_string(dir.outside("counter")).unwrap(), "2");
}

#[test]
fn build_failure_is_not_rerun() {
    let dir = TempDir::new();
    let Some(check) = pytest_check(&dir) else { return };
    fs::write(dir.path("test_a.py"), r#"import os
with open(os.environ['COUNTER'], 'a') as f:
    f.write('x')
import jin_no_such_module
"#).unwrap();
    let result = dir.run(&check);
    assert_eq!(result.outcome.verdict, Verdict::Failed, "{}", result.outcome.reason);
    assert!(result.outcome.reason.starts_with("the build failed: "), "{}", result.outcome.reason);
    assert_eq!(fs::read_to_string(dir.outside("counter")).unwrap(), "x");
}
