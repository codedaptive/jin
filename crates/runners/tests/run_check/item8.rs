use super::support::{check, shell, TempDir};
use checks::Kind;
use procio::Outcome;
use receipts::Verdict;
use runners::TestOutcome;
use std::fs;

#[test]
fn only_ignored_cargo_tests_are_no_tests() {
    let dir = TempDir::new();
    fs::create_dir(dir.path("src")).unwrap();
    fs::write(dir.path(".gitignore"), "Cargo.lock\n").unwrap();
    fs::write(dir.path("Cargo.toml"), "[package]\nname = \"ignored-tests\"\nversion = \"0.1.0\"\nedition = \"2021\"\n").unwrap();
    fs::write(dir.path("src/lib.rs"), "#[test]\n#[ignore]\nfn ignored_one() {}\n#[test]\n#[ignore]\nfn ignored_two() {}\n").unwrap();
    let mut check = check(Kind::Test, Some("cargo"), &["cargo", "test", "--offline"]);
    // The inner cargo gets its own build folder and cargo home outside the cover, and no compiler wrapper, so it
    // shares no lock with another cargo on the machine and never waits on one.
    check.env.insert("CARGO_TARGET_DIR".into(), dir.outside("target").to_str().unwrap().into());
    check.env.insert("CARGO_HOME".into(), dir.outside("cargo-home").to_str().unwrap().into());
    check.env.insert("RUSTC_WRAPPER".into(), String::new());

    let result = dir.run(&check);
    assert_eq!(result.outcome.verdict, Verdict::NoTests, "{}", result.outcome.reason);
    assert_eq!(result.entries.len(), 2);
    assert!(result.entries.iter().all(|entry| entry.outcome == TestOutcome::Skipped));
    assert!(matches!(result.report.unwrap().outcome, Outcome::Exited { code: 0 }));
}

#[test]
fn broken_phrase_in_command_output_breaks_the_run() {
    let dir = TempDir::new();
    let mut check = check(Kind::Command, None, &shell("echo 'registry unreachable'", "echo registry unreachable"));
    check.broken_when.push("registry unreachable".into());

    let result = dir.run(&check);
    assert_eq!(result.outcome.verdict, Verdict::Broken, "{}", result.outcome.reason);
    assert!(result.outcome.reason.contains("registry unreachable"), "{}", result.outcome.reason);
    assert!(result.entries.is_empty());
    assert!(fs::read_to_string(dir.outside("output.log")).unwrap().contains("registry unreachable"));
}

#[test]
fn missing_declared_tool_starts_nothing() {
    let dir = TempDir::new();
    let tool = format!("jin-no-such-tool-{}", dir.0.file_name().unwrap().to_str().unwrap());
    let mut check = check(Kind::Command, None, &shell("touch marker", "type nul>marker"));
    check.tools.push(tool.clone());

    let result = dir.run(&check);
    assert_eq!(result.outcome.verdict, Verdict::NotAvailable, "{}", result.outcome.reason);
    assert_eq!(result.outcome.reason, tool);
    assert!(result.report.is_none());
    assert!(!dir.path("marker").exists());
    assert!(!dir.outside("output.log").exists());
}
