use super::support::{junit_check, TempDir, PASSING_XML};
use receipts::Verdict;
use runners::TestOutcome;
use std::fs;

#[test]
fn stale_results_are_moved_aside_and_missing_new_results_break_the_run() {
    let dir = TempDir::new();
    fs::write(dir.path("results.xml"), PASSING_XML).unwrap();
    let check = junit_check("true", "exit 0");

    let result = dir.run(&check);
    assert_eq!(result.outcome.verdict, Verdict::Broken, "{}", result.outcome.reason);
    assert!(!dir.path("results.xml").exists());
    let saved = fs::read_dir(dir.outside("scratch"))
        .unwrap()
        .map(|entry| fs::read_to_string(entry.unwrap().path()).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(saved, vec![PASSING_XML]);
}

#[test]
fn identical_fresh_results_are_read_and_proven() {
    let dir = TempDir::new();
    fs::write(dir.path("results.xml"), PASSING_XML).unwrap();
    fs::write(dir.path("fixture.xml"), PASSING_XML).unwrap();
    let check = junit_check("cp fixture.xml results.xml", "copy /Y fixture.xml results.xml >nul");

    let result = dir.run(&check);
    assert_eq!(result.outcome.verdict, Verdict::Proven, "{}", result.outcome.reason);
    assert_eq!(result.entries.len(), 1);
    assert_eq!(result.entries[0].name, "passes_again");
    assert_eq!(result.entries[0].outcome, TestOutcome::Passed);
    assert_eq!(fs::read_to_string(dir.path("results.xml")).unwrap(), PASSING_XML);
}
