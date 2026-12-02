use super::{expected_version::expected_version, fixture::fixture, run::run, support::TempDir};
use receipts::Verdict;
use runners::TestOutcome;
use std::fs;

pub fn exercise(words: &[&str]) {
    let dir = TempDir::new();
    fs::write(dir.path(".gitignore"), "__pypackages__/\n.pdm-python\n.pdm.toml\n.venv/\n").unwrap();
    fs::write(dir.path("pyproject.toml"), r#"
[project]
name = "launcher-fixture"
version = "0.0.0"
[tool.hatch.envs.default]
system-packages = true
skip-install = true
"#).unwrap();
    fs::write(dir.path("Pipfile"), "[packages]\n[dev-packages]\n").unwrap();
    fs::write(dir.path("test_sample.py"), r#"import os
from pathlib import Path

def test_flaky():
    counter = Path(os.environ['COUNTER'])
    n = int(counter.read_text()) + 1 if counter.exists() else 1
    counter.write_text(str(n))
    assert n > 1, f'run {n}'

def test_stable():
    with open(os.environ['STABLE'], 'a') as f:
        f.write('x')
"#).unwrap();
    let check = fixture(&dir, "pytest", words);
    let expected = expected_version(&dir, &check, "pytest");
    let (result, versions) = run(&dir, &check);
    let log = fs::read_to_string(dir.outside("output.log")).unwrap_or_default();
    assert_eq!(result.outcome.verdict, Verdict::Proven, "{}\n{log}", result.outcome.reason);
    assert_eq!(result.entries.len(), 2, "{log}\n{:?}", result.entries);
    for (name, flaky) in [("test_sample.py::test_flaky", true), ("test_sample.py::test_stable", false)] {
        let entries: Vec<_> = result.entries.iter().filter(|entry| entry.name == name).collect();
        assert_eq!(entries.len(), 1, "{name}\n{log}\n{:?}", result.entries);
        assert_eq!(entries[0].outcome, TestOutcome::Passed, "{name}\n{log}");
        assert_eq!(entries[0].flaky, flaky, "{name}\n{log}");
    }
    assert_eq!(fs::read_to_string(dir.outside("counter")).unwrap(), "2", "{log}");
    assert_eq!(fs::read_to_string(dir.outside("stable")).unwrap(), "x", "{log}");
    assert_eq!(versions.get("pytest"), Some(&expected), "{versions:?}\n{log}");
    let status_versions = runners::tool_versions(&check, &dir.path(""));
    assert!(!status_versions.contains_key("pytest"), "{status_versions:?}");
}
