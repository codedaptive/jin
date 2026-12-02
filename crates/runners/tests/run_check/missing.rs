use super::support::{junit_check, TempDir, PASSING_XML};
use receipts::Verdict;
use runners::RunOptions;
use std::fs;

#[test]
fn missing_tests_are_sorted_facts_and_do_not_change_passing_outcome() {
    let dir = TempDir::new();
    fs::write(dir.path("fixture.xml"), PASSING_XML).unwrap();
    let check = junit_check("cp fixture.xml results.xml", "copy /Y fixture.xml results.xml >nul");
    let options = RunOptions {
        last_tests: Some(vec!["removed_two".into(), "passes_again".into(), "removed_one".into()]),
        ..RunOptions::default()
    };

    let result = dir.run_with(&check, &options);
    assert_eq!(result.outcome.verdict, Verdict::Proven, "{}", result.outcome.reason);
    assert_eq!(result.outcome.reason, "");
    assert_eq!(result.outcome.exit_code, Some(0));
    assert_eq!(result.missing, vec!["removed_one", "removed_two"]);
}

#[test]
fn no_previous_test_list_has_no_missing_tests() {
    let dir = TempDir::new();
    fs::write(dir.path("fixture.xml"), PASSING_XML).unwrap();
    let check = junit_check("cp fixture.xml results.xml", "copy /Y fixture.xml results.xml >nul");

    let result = dir.run(&check);
    assert_eq!(result.outcome.verdict, Verdict::Proven, "{}", result.outcome.reason);
    assert!(result.missing.is_empty());
}
