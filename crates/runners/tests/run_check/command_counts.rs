use super::support::{check, shell, TempDir};
use checks::{runner_from_run, Kind};
use receipts::Verdict;
use runners::TestOutcome;
use std::fs;
use std::process::Command;

#[test]
fn cargo_command_counts_passing_test() {
    if !Command::new("cargo").arg("--version").output().is_ok_and(|out| out.status.success()) {
        eprintln!("cargo --version cannot be run; skipping cargo zone test");
        return;
    }
    let dir = TempDir::new();
    fs::create_dir(dir.path("src")).unwrap();
    fs::write(dir.path(".gitignore"), "Cargo.lock\n").unwrap();
    fs::write(dir.path("Cargo.toml"), "[package]\nname = \"command-counts\"\nversion = \"0.1.0\"\nedition = \"2021\"\n").unwrap();
    fs::write(dir.path("src/lib.rs"), "#[test]\nfn adds() {}\n").unwrap();
    let words = ["cargo", "test"];
    let run: Vec<String> = words.iter().map(|word| (*word).into()).collect();
    let runner = runner_from_run(&run);
    assert_eq!(runner, Some("cargo"));
    let mut check = check(Kind::Command, runner, &words);
    check.env.insert("CARGO_TARGET_DIR".into(), dir.outside("target").to_str().unwrap().into());
    check.env.insert("CARGO_HOME".into(), dir.outside("cargo-home").to_str().unwrap().into());
    check.env.insert("CARGO_NET_OFFLINE".into(), "true".into());
    check.env.insert("RUSTC_WRAPPER".into(), String::new());

    let result = dir.run(&check);
    assert_eq!(result.outcome.verdict, Verdict::Proven, "{}", result.outcome.reason);
    assert_eq!(result.outcome.exit_code, Some(0));
    assert_eq!(result.entries.len(), 1);
    assert_eq!(result.entries[0].name, "adds");
    assert_eq!(result.entries[0].outcome, TestOutcome::Passed);
    assert!(!result.tests_not_counted);
}

#[test]
fn command_without_test_results_is_not_counted() {
    let dir = TempDir::new();
    let check = check(Kind::Command, None, &shell("echo lint clean", "echo lint clean"));

    let result = dir.run(&check);
    assert_eq!(result.outcome.verdict, Verdict::Proven, "{}", result.outcome.reason);
    assert_eq!(result.outcome.exit_code, Some(0));
    assert!(result.entries.is_empty());
    assert!(result.tests_not_counted);
}

#[test]
fn command_counts_failures_without_changing_verdict_or_rerunning() {
    let dir = TempDir::new();
    let check = check(Kind::Command, Some("cargo"), &shell(
        "printf '%s\n' 'running 2 tests' 'test adds ... ok' 'test subtracts ... FAILED' 'test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s'",
        "echo running 2 tests & echo test adds ... ok & echo test subtracts ... FAILED & echo test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s",
    ));

    let result = dir.run(&check);
    assert_eq!(result.outcome.verdict, Verdict::Proven, "{}", result.outcome.reason);
    assert_eq!(result.outcome.exit_code, Some(0));
    assert_eq!(result.entries.len(), 2);
    for (name, outcome) in [("adds", TestOutcome::Passed), ("subtracts", TestOutcome::Failed)] {
        let entries: Vec<_> = result.entries.iter().filter(|entry| entry.name == name).collect();
        assert_eq!(entries.len(), 1, "{name}");
        assert_eq!(entries[0].outcome, outcome, "{name}");
        assert!(!entries[0].flaky, "{name}");
    }
    assert!(!result.tests_not_counted);
    assert!(fs::read_dir(dir.outside("scratch")).unwrap().all(|entry|
        !entry.unwrap().file_name().to_string_lossy().starts_with("rerun-failed-")));
}
