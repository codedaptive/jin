use super::support::{check, require_tool, TempDir};
use checks::Kind;
use receipts::Verdict;
use runners::{CheckRun, TestOutcome};
use std::fs;
use std::process::Command;
/// Runs a pytest check of `words` in a throwaway repository holding `file` (name, contents) if given; fails the test
/// when pytest is not on PATH.
fn run_pytest(file: Option<(&str, &str)>, words: &[&str]) -> CheckRun {
    require_tool("pytest");
    let dir = TempDir::new();
    if let Some((name, contents)) = file {
        fs::write(dir.path(name), contents).unwrap();
    }
    let mut check = check(Kind::Test, Some("pytest"), words);
    check.env.insert("PYTHONDONTWRITEBYTECODE".into(), "1".into());
    dir.run(&check)
}

#[test]
#[ignore = "helper, not a test: missing_pytest_fails_the_row starts it with JIN_TEST_PYTEST_ABSENT set and no programs on PATH"]
fn missing_pytest_fails_the_row_inner() {
    if std::env::var_os("JIN_TEST_PYTEST_ABSENT").is_none() {
        return;
    }
    let _ = run_pytest(None, &["pytest"]);
    println!("pytest row passed without pytest");
}

#[test]
fn missing_pytest_fails_the_row() {
    let dir = TempDir::new();
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--ignored", "pytest::missing_pytest_fails_the_row_inner", "--exact", "--nocapture", "--test-threads=1"])
        .env("JIN_TEST_PYTEST_ABSENT", "1")
        .env("PATH", dir.outside("scratch"))
        .output()
        .unwrap();
    let combined = format!("{}\n{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    assert!(!output.status.success(), "child unexpectedly passed:\n{combined}");
    assert!(combined.contains("could not finish: pytest"), "{combined}");
    assert!(combined.contains("1 failed"), "{combined}");
    assert!(!combined.contains("pytest row passed without pytest"), "{combined}");
}

#[test]
fn pytest_parametrized_rows_and_skip() {
    let result = run_pytest(Some(("test_a.py", r#"import pytest

@pytest.mark.parametrize("a,b", [(1, 1), (2, 3)])
def test_x(a, b):
    assert a == b

@pytest.mark.skip(reason="no")
def test_s():
    pass
"#)), &["pytest", "-v", "-p", "no:cacheprovider"]);
    assert_eq!(result.outcome.verdict, Verdict::Failed, "{}", result.outcome.reason);
    for (name, outcome) in [
        ("test_a.py::test_x[1-1]", TestOutcome::Passed),
        ("test_a.py::test_x[2-3]", TestOutcome::Failed),
        ("test_a.py::test_s", TestOutcome::Skipped),
    ] {
        let entries: Vec<_> = result.entries.iter().filter(|entry| entry.name == name).collect();
        assert_eq!(entries.len(), 1, "{name}");
        assert_eq!(entries[0].outcome, outcome, "{name}");
    }
}

#[test]
fn plain_form_entries() {
    let result = run_pytest(
        Some(("test_a.py", "import pytest\ndef test_x():\n    assert True\n@pytest.mark.skip(reason='no')\ndef test_s():\n    pass\n")),
        &["pytest", "-p", "no:cacheprovider"],
    );
    assert_eq!(result.outcome.verdict, Verdict::Proven, "{}", result.outcome.reason);
    for (name, outcome) in [
        ("test_a.py::test_x", TestOutcome::Passed),
        ("test_a.py::test_s", TestOutcome::Skipped),
    ] {
        let entries: Vec<_> = result.entries.iter().filter(|entry| entry.name == name).collect();
        assert_eq!(entries.len(), 1, "{name}");
        assert_eq!(entries[0].outcome, outcome, "{name}");
    }
}

#[test]
fn pytest_all_pass() {
    let result = run_pytest(Some(("test_a.py", "def test_x():\n    assert True\n")), &["pytest", "-v", "-p", "no:cacheprovider"]);
    assert_eq!(result.outcome.verdict, Verdict::Proven, "{}", result.outcome.reason);
    let entries: Vec<_> = result.entries.iter().filter(|entry| entry.name == "test_a.py::test_x").collect();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].outcome, TestOutcome::Passed);
}

#[test]
fn pytest_only_skipped() {
    let result = run_pytest(Some(("test_a.py", "import pytest\n@pytest.mark.skip(reason='no')\ndef test_s():\n    pass\n")), &["pytest", "-v", "-p", "no:cacheprovider"]);
    assert_eq!(result.outcome.verdict, Verdict::NoTests, "{}", result.outcome.reason);
}

#[test]
fn pytest_collection_error() {
    let result = run_pytest(Some(("test_b.py", "import jin_no_such_module\n")), &["pytest", "-v", "-p", "no:cacheprovider"]);
    assert_eq!(result.outcome.verdict, Verdict::Failed, "{}", result.outcome.reason);
    assert!(result.outcome.reason.starts_with("the build failed: "), "{}", result.outcome.reason);
    assert!(result.outcome.reason.contains("jin_no_such_module"), "{}", result.outcome.reason);
}

#[test]
fn pytest_no_test_files() {
    let result = run_pytest(None, &["pytest", "-v", "-p", "no:cacheprovider"]);
    assert_eq!(result.outcome.verdict, Verdict::NoTests, "{}", result.outcome.reason);
}
