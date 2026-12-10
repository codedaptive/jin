use super::support::{check, require_tool, TempDir};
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

/// A verbose pytest check whose COUNTER, STABLE and RUN_DIRS files sit beside `dir`'s repository; fails the test when
/// pytest is not on PATH.
fn pytest_check(dir: &TempDir) -> Check {
    require_tool("pytest");
    let mut check = check(Kind::Test, Some("pytest"), &["pytest", "-v", "-p", "no:cacheprovider"]);
    check.env.insert("PYTHONDONTWRITEBYTECODE".into(), "1".into());
    check.env.insert("COUNTER".into(), dir.outside("counter").to_string_lossy().into_owned());
    check.env.insert("STABLE".into(), dir.outside("stable").to_string_lossy().into_owned());
    check.env.insert("RUN_DIRS".into(), dir.outside("run_dirs").to_string_lossy().into_owned());
    check
}

fn assert_no_rerun_log(dir: &TempDir) {
    assert!(fs::read_dir(dir.outside("scratch")).unwrap().all(|entry|
        !entry.unwrap().file_name().to_string_lossy().starts_with("rerun-failed-")));
}

#[test]
fn flaky_then_pass() {
    let dir = TempDir::new();
    let check = pytest_check(&dir);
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
    let check = pytest_check(&dir);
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
    let check = pytest_check(&dir);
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
    let check = pytest_check(&dir);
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
    let check = pytest_check(&dir);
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
    let check = pytest_check(&dir);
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

#[cfg(unix)]
#[test]
fn rerun_that_cannot_execute_keeps_the_first_run() {
    use super::support::{git, script};
    use std::os::unix::fs::PermissionsExt;

    let dir = TempDir::new();
    let mut check = pytest_check(&dir);
    check.run[0] = "./tools/pytest".into();
    check.env.insert("WRAPPER_CALLS".into(), dir.outside("wrapper_calls").to_string_lossy().into_owned());
    fs::create_dir_all(dir.path("tools")).unwrap();
    script(
        &dir.path("tools/pytest"),
        r#"if [ "$1" = "--version" ]; then
  exec pytest "$@"
fi
if [ -f "$WRAPPER_CALLS" ]; then
  printf x >> "$WRAPPER_CALLS"
  exec ./tools/child
fi
printf x > "$WRAPPER_CALLS"
exec pytest "$@"
"#,
        "",
    );
    fs::write(dir.path("tools/child"), "#!/bin/sh\nexit 0\n").unwrap();
    fs::set_permissions(dir.path("tools/child"), fs::Permissions::from_mode(0o644)).unwrap();
    fs::write(dir.path("test_a.py"), "def test_x():\n    assert False, 'run 1'\n").unwrap();
    git(&dir, &["add", "-A"]);
    git(&dir, &["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-q", "-m", "fixture"]);

    let shell = Command::new("sh").args(["-c", "exec ./tools/child"]).current_dir(dir.path("")).output().unwrap();
    assert_eq!(shell.status.code(), Some(126), "{}", String::from_utf8_lossy(&shell.stderr));

    let result = dir.run(&check);
    assert_eq!(result.outcome.verdict, Verdict::Failed, "{}", result.outcome.reason);
    assert_eq!(result.outcome.exit_code, Some(1));
    assert_eq!(result.entries.len(), 1);
    let entry = &result.entries[0];
    assert_eq!(entry.name, "test_a.py::test_x");
    assert_eq!(entry.outcome, TestOutcome::Failed);
    assert!(!entry.flaky);
    assert!(entry.message.as_deref().unwrap().contains("run 1"), "{entry:?}");
    let reason = &result.outcome.reason;
    assert!(reason.contains(
        "the rerun of the failing tests could not run: ./tools/pytest is in the repository \
         but cannot be executed: exit 126"
    ), "{reason}");
    // The shell's wording for the refused exec varies (`Permission denied` or `cannot execute`), so the test asserts
    // neither; the line Jin quotes names the child either way.
    assert!(reason.contains("tools/child"), "{reason}");
    assert_eq!(fs::read_to_string(dir.outside("wrapper_calls")).unwrap(), "xx");
}

#[cfg(unix)]
#[test]
fn rerun_that_is_killed_keeps_the_first_run() {
    use super::support::{git, script};

    let dir = TempDir::new();
    let mut check = pytest_check(&dir);
    check.run[0] = "./tools/pytest".into();
    check.env.insert("WRAPPER_CALLS".into(), dir.outside("wrapper_calls").to_string_lossy().into_owned());
    fs::create_dir_all(dir.path("tools")).unwrap();
    script(
        &dir.path("tools/pytest"),
        r#"if [ "$1" = "--version" ]; then
  exec pytest "$@"
fi
if [ -f "$WRAPPER_CALLS" ]; then
  printf x >> "$WRAPPER_CALLS"
  kill -KILL $$
fi
printf x > "$WRAPPER_CALLS"
exec pytest "$@"
"#,
        "",
    );
    fs::write(dir.path("test_a.py"), "def test_x():\n    assert False, 'run 1'\n").unwrap();
    git(&dir, &["add", "-A"]);
    git(&dir, &["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-q", "-m", "fixture"]);

    let result = dir.run(&check);
    assert_eq!(result.outcome.verdict, Verdict::Failed, "{}", result.outcome.reason);
    assert_eq!(result.outcome.exit_code, Some(1));
    assert_eq!(result.entries.len(), 1);
    let entry = &result.entries[0];
    assert_eq!(entry.name, "test_a.py::test_x");
    assert_eq!(entry.outcome, TestOutcome::Failed);
    assert!(!entry.flaky);
    assert!(entry.message.as_deref().unwrap().contains("run 1"), "{entry:?}");
    assert_eq!(
        result.outcome.reason,
        "the rerun of the failing tests did not finish: the run was killed by signal 9, which ccjin did not send"
    );
    assert_eq!(fs::read_to_string(dir.outside("wrapper_calls")).unwrap(), "xx");
}

#[cfg(unix)]
#[test]
fn a_killed_rerun_that_printed_a_disk_line_keeps_the_first_run() {
    use super::support::{git, script};

    let dir = TempDir::new();
    let mut check = pytest_check(&dir);
    check.run[0] = "./tools/pytest".into();
    check.env.insert("WRAPPER_CALLS".into(), dir.outside("wrapper_calls").to_string_lossy().into_owned());
    fs::create_dir_all(dir.path("tools")).unwrap();
    script(
        &dir.path("tools/pytest"),
        r#"if [ "$1" = "--version" ]; then
  exec pytest "$@"
fi
if [ -f "$WRAPPER_CALLS" ]; then
  printf x >> "$WRAPPER_CALLS"
  printf '   write /tmp/x: No space left on device\n'
  kill -KILL $$
fi
printf x > "$WRAPPER_CALLS"
exec pytest "$@"
"#,
        "",
    );
    fs::write(dir.path("test_a.py"), "def test_x():\n    assert False, 'run 1'\n").unwrap();
    git(&dir, &["add", "-A"]);
    git(&dir, &["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-q", "-m", "fixture"]);

    let result = dir.run(&check);
    assert_eq!(result.outcome.verdict, Verdict::Failed, "{}", result.outcome.reason);
    assert_eq!(result.outcome.exit_code, Some(1));
    assert_eq!(result.entries.len(), 1);
    let entry = &result.entries[0];
    assert_eq!(entry.name, "test_a.py::test_x");
    assert_eq!(entry.outcome, TestOutcome::Failed);
    assert!(!entry.flaky);
    assert!(entry.message.as_deref().unwrap().contains("run 1"), "{entry:?}");
    assert_eq!(fs::read_to_string(dir.outside("wrapper_calls")).unwrap(), "xx");
    assert_eq!(
        result.outcome.reason,
        "the rerun of the failing tests could not run: write /tmp/x: No space left on device"
    );
}

#[cfg(unix)]
#[test]
fn rerun_past_its_limit_keeps_the_first_run() {
    use super::support::{git, script};

    let dir = TempDir::new();
    let mut check = pytest_check(&dir);
    // The limit bounds the first run as well as the rerun, so the first pytest run must finish inside it to reach the
    // rerun; 20 s is far above a one-test pytest run on a loaded machine. The rerun sleeps until it is killed, and the
    // limit comes long before the 600 s idle window, so the rerun ends over its limit, never as idle.
    check.limit_secs = Some(20);
    check.run[0] = "./tools/pytest".into();
    check.env.insert("WRAPPER_CALLS".into(), dir.outside("wrapper_calls").to_string_lossy().into_owned());
    fs::create_dir_all(dir.path("tools")).unwrap();
    script(
        &dir.path("tools/pytest"),
        r#"if [ "$1" = "--version" ]; then
  exec pytest "$@"
fi
if [ -f "$WRAPPER_CALLS" ]; then
  printf x >> "$WRAPPER_CALLS"
  exec sleep 3600
fi
printf x > "$WRAPPER_CALLS"
exec pytest "$@"
"#,
        "",
    );
    fs::write(dir.path("test_a.py"), "def test_x():\n    assert False, 'run 1'\n").unwrap();
    git(&dir, &["add", "-A"]);
    git(&dir, &["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-q", "-m", "fixture"]);

    let result = dir.run(&check);
    assert_eq!(result.outcome.verdict, Verdict::Failed, "{}", result.outcome.reason);
    assert_eq!(result.outcome.exit_code, Some(1));
    assert_eq!(result.entries.len(), 1);
    let entry = &result.entries[0];
    assert_eq!(entry.name, "test_a.py::test_x");
    assert_eq!(entry.outcome, TestOutcome::Failed);
    assert!(!entry.flaky);
    assert!(entry.message.as_deref().unwrap().contains("run 1"), "{entry:?}");
    assert_eq!(
        result.outcome.reason,
        "the rerun of the failing tests did not finish: the run passed the check's limit"
    );
    assert_eq!(fs::read_to_string(dir.outside("wrapper_calls")).unwrap(), "xx");
}

#[cfg(unix)]
#[test]
fn rerun_whose_program_is_gone_keeps_the_first_run() {
    use super::support::{git, script};

    let dir = TempDir::new();
    let mut check = pytest_check(&dir);
    check.run[0] = "./tools/pytest".into();
    // As the check file's reader sets it for an in-repository program, which is then covered whatever `cover` says;
    // `ignore` keeps the wrapper's own removal out of the covered hash, else the run is `broken` (`stood_still`).
    check.starts = Some("tools/pytest".into());
    check.ignore = vec!["tools/pytest".into()];
    fs::create_dir_all(dir.path("tools")).unwrap();
    script(
        &dir.path("tools/pytest"),
        r#"if [ "$1" = "--version" ]; then
  exec pytest "$@"
fi
rm -f "$0"
exec pytest "$@"
"#,
        "",
    );
    fs::write(dir.path("test_a.py"), "def test_x():\n    assert False, 'run 1'\n").unwrap();
    git(&dir, &["add", "-A"]);
    git(&dir, &["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-q", "-m", "fixture"]);

    let result = dir.run(&check);
    assert_eq!(result.outcome.verdict, Verdict::Failed, "{}", result.outcome.reason);
    assert_eq!(result.outcome.exit_code, Some(1));
    assert_eq!(result.entries.len(), 1);
    let entry = &result.entries[0];
    assert_eq!(entry.name, "test_a.py::test_x");
    assert_eq!(entry.outcome, TestOutcome::Failed);
    assert!(!entry.flaky);
    assert!(entry.message.as_deref().unwrap().contains("run 1"), "{entry:?}");
    let reason = &result.outcome.reason;
    assert!(reason.contains(
        "the rerun of the failing tests could not run: ./tools/pytest is in the repository but missing"
    ), "{reason}");
}

#[test]
fn build_failure_is_not_rerun() {
    let dir = TempDir::new();
    let check = pytest_check(&dir);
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
