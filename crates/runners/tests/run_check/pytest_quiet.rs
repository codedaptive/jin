use super::support::{check, TempDir};
use checks::Kind;
use receipts::Verdict;
use runners::TestOutcome;
use std::fs;
use std::process::Command;

#[test]
fn pytest_quiet_reports_each_test() {
    let version_dir = TempDir::new();
    assert!(
        Command::new("pytest")
            .arg("--version")
            .current_dir(version_dir.path("."))
            .output()
            .is_ok_and(|output| output.status.success()),
        "pytest --version could not run successfully; pytest is required for this test"
    );

    let passing = "import pytest\ndef test_a():\n    assert True\ndef test_b():\n    assert True\n@pytest.mark.skip(reason='no')\ndef test_s():\n    pass\n";
    let failing = "import pytest\ndef test_a():\n    assert True\ndef test_b():\n    assert False\n@pytest.mark.skip(reason='no')\ndef test_s():\n    pass\n";
    let rows = [
        ("-q passing", &["-q"][..], passing, Verdict::Proven, TestOutcome::Passed),
        ("-q failing", &["-q"][..], failing, Verdict::Failed, TestOutcome::Failed),
        ("-qq passing", &["-qq"][..], passing, Verdict::Proven, TestOutcome::Passed),
        ("-qq failing", &["-qq"][..], failing, Verdict::Failed, TestOutcome::Failed),
        ("-q -v passing", &["-q", "-v"][..], passing, Verdict::Proven, TestOutcome::Passed),
    ];
    let mut failed = Vec::new();
    for (row, verbosity, source, verdict, test_b) in rows {
        let result = std::panic::catch_unwind(|| {
            let dir = TempDir::new();
            fs::write(dir.path("test_a.py"), source).unwrap();
            let words: Vec<_> = ["pytest"].into_iter().chain(verbosity.iter().copied()).chain(["-p", "no:cacheprovider"]).collect();
            let mut check = check(Kind::Test, Some("pytest"), &words);
            check.env.insert("PYTHONDONTWRITEBYTECODE".into(), "1".into());
            let result = dir.run(&check);
            assert_eq!(result.outcome.verdict, verdict, "{row}: {}", result.outcome.reason);
            assert_eq!(result.entries.len(), 3, "{row}: entry count");
            for (name, outcome) in [
                ("test_a.py::test_a", TestOutcome::Passed),
                ("test_a.py::test_b", test_b),
                ("test_a.py::test_s", TestOutcome::Skipped),
            ] {
                let entries: Vec<_> = result.entries.iter().filter(|entry| entry.name == name).collect();
                assert_eq!(entries.len(), 1, "{row}: {name} count");
                assert_eq!(entries[0].outcome, outcome, "{row}: {name} outcome");
            }
        });
        if result.is_err() {
            failed.push(row);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
