use std::path::Path;

use checks::Kind;

use super::reach_command::reach_command;
use super::reach_command_or_reason_tests::check;

#[test]
fn reach_command_returns_only_a_narrowed_command() {
    for (kind, runner, run, file, expected) in [
        (Kind::Test, Some("pytest"), "pytest -q", "tests/test_a.py", Some(["pytest", "-q", "tests/test_a.py"])),
        (Kind::Test, Some("swift"), "swift test", "Tests/AT/AT.swift", None),
        (Kind::Command, None, "pytest -q", "tests/test_a.py", None),
    ] {
        let got = reach_command(&check(kind, runner, "jin.toml", run), &[file.into()], Path::new("/repo"));
        assert_eq!(got, expected.map(|words| words.map(String::from).to_vec()), "{kind:?} {run}");
    }
}
