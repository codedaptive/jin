use super::support::{check, TempDir};
use checks::Kind;
use receipts::Verdict;
use runners::{CheckRun, TestOutcome};
use std::fs;
use std::process::Command;

fn run_pytest(file: Option<(&str, &str)>, words: &[&str]) -> Option<CheckRun> {
    if !Command::new("pytest").arg("--version").output().is_ok_and(|out| out.status.success()) {
        eprintln!("pytest --version cannot be run; skipping pytest zone test");
        return None;
    }
    let dir = TempDir::new();
    if let Some((name, contents)) = file {
        fs::write(dir.path(name), contents).unwrap();
    }
    let mut check = check(Kind::Test, Some("pytest"), words);
    check.env.insert("PYTHONDONTWRITEBYTECODE".into(), "1".into());
    Some(dir.run(&check))
}

#[test]
fn pytest_parametrized_rows_and_skip() {
    let Some(result) = run_pytest(Some(("test_a.py", r#"import pytest

@pytest.mark.parametrize("a,b", [(1, 1), (2, 3)])
def test_x(a, b):
    assert a == b

@pytest.mark.skip(reason="no")
def test_s():
    pass
"#)), &["pytest", "-v", "-p", "no:cacheprovider"]) else { return };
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
    let Some(result) = run_pytest(
        Some(("test_a.py", "import pytest\ndef test_x():\n    assert True\n@pytest.mark.skip(reason='no')\ndef test_s():\n    pass\n")),
        &["pytest", "-p", "no:cacheprovider"],
    ) else { return };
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
    let Some(result) = run_pytest(Some(("test_a.py", "def test_x():\n    assert True\n")), &["pytest", "-v", "-p", "no:cacheprovider"]) else { return };
    assert_eq!(result.outcome.verdict, Verdict::Proven, "{}", result.outcome.reason);
    let entries: Vec<_> = result.entries.iter().filter(|entry| entry.name == "test_a.py::test_x").collect();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].outcome, TestOutcome::Passed);
}

#[test]
fn pytest_only_skipped() {
    let Some(result) = run_pytest(Some(("test_a.py", "import pytest\n@pytest.mark.skip(reason='no')\ndef test_s():\n    pass\n")), &["pytest", "-v", "-p", "no:cacheprovider"]) else { return };
    assert_eq!(result.outcome.verdict, Verdict::NoTests, "{}", result.outcome.reason);
}

#[test]
fn pytest_collection_error() {
    let Some(result) = run_pytest(Some(("test_b.py", "import tensile_no_such_module\n")), &["pytest", "-v", "-p", "no:cacheprovider"]) else { return };
    assert_eq!(result.outcome.verdict, Verdict::Failed, "{}", result.outcome.reason);
    assert!(result.outcome.reason.starts_with("the build failed: "), "{}", result.outcome.reason);
    assert!(result.outcome.reason.contains("tensile_no_such_module"), "{}", result.outcome.reason);
}

#[test]
fn pytest_no_test_files() {
    let Some(result) = run_pytest(None, &["pytest", "-v", "-p", "no:cacheprovider"]) else { return };
    assert_eq!(result.outcome.verdict, Verdict::NoTests, "{}", result.outcome.reason);
}
