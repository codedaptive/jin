use super::support::{check, junit_check, shell, TempDir, FAILING_XML, PASSING_XML};
use checks::Kind;
use receipts::Verdict;
use runners::TestOutcome;
use std::fs;

#[test]
fn failing_junit_results_give_failed_with_the_named_entry() {
    let dir = TempDir::new();
    fs::write(dir.path("fixture.xml"), FAILING_XML).unwrap();
    let check = junit_check("cp fixture.xml results.xml", "copy /Y fixture.xml results.xml >nul");

    let result = dir.run(&check);
    assert_eq!(result.outcome.verdict, Verdict::Failed, "{}", result.outcome.reason);
    assert_eq!(result.entries.len(), 1);
    assert_eq!(result.entries[0].name, "fails_now");
    assert_eq!(result.entries[0].outcome, TestOutcome::Failed);
}

#[test]
fn command_runs_in_the_check_files_folder() {
    let dir = TempDir::new();
    fs::create_dir(dir.path("sub")).unwrap();
    fs::write(dir.path(".gitignore"), "sub/marker\n").unwrap();
    let mut check = check(Kind::Command, None, &shell("echo here > marker", "echo here>marker"));
    check.file = "sub/tensile.toml".into();

    let result = dir.run(&check);
    assert_eq!(result.outcome.verdict, Verdict::Proven, "{}", result.outcome.reason);
    assert!(result.entries.is_empty());
    // cmd ends the line it echoes with CRLF.
    let written = if cfg!(windows) { "here\r\n" } else { "here\n" };
    assert_eq!(fs::read_to_string(dir.path("sub/marker")).unwrap(), written);
    assert!(!dir.path("marker").exists());
}

#[test]
fn subfolder_junit_moves_only_its_repository_relative_results() {
    let dir = TempDir::new();
    fs::create_dir_all(dir.path("sub/out")).unwrap();
    fs::write(dir.path("sub/fixture.xml"), PASSING_XML).unwrap();
    fs::write(dir.path("sub/out/results.xml"), FAILING_XML).unwrap();
    fs::write(dir.path("results.xml"), "root results\n").unwrap();
    let mut check = junit_check("cp fixture.xml out/results.xml", "copy /Y fixture.xml out\\results.xml >nul");
    check.file = "sub/tensile.toml".into();
    check.results = Some("sub/out/results.xml".into());

    let result = dir.run(&check);
    assert_eq!(result.outcome.verdict, Verdict::Proven, "{}", result.outcome.reason);
    assert_eq!(result.entries.len(), 1);
    assert_eq!(result.entries[0].name, "passes_again");
    assert_eq!(result.entries[0].outcome, TestOutcome::Passed);
    assert_eq!(fs::read_to_string(dir.outside("scratch/before-run-results.xml")).unwrap(), FAILING_XML);
    assert_eq!(fs::read_to_string(dir.path("results.xml")).unwrap(), "root results\n");
}
