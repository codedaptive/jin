use super::junit_verdict::junit_verdict;
use crate::{TestEntry, TestOutcome, Verdict};

fn read(outcomes: &[TestOutcome]) -> Result<Vec<TestEntry>, String> {
    Ok(outcomes.iter().enumerate().map(|(i, &outcome)| TestEntry::new(format!("t{i}"), outcome)).collect())
}

fn broken(reason: &str) -> Verdict {
    Verdict::Broken { reason: reason.to_string() }
}

const PASSED: TestOutcome = TestOutcome::Passed;
const FAILED: TestOutcome = TestOutcome::Failed;
const SKIPPED: TestOutcome = TestOutcome::Skipped;

#[test]
fn passed_tests_and_exit_zero_are_proven() {
    assert_eq!(junit_verdict(&read(&[PASSED, SKIPPED]), Some(0), "", &[]), Verdict::Proven);
}

#[test]
fn a_broken_when_line_wins_over_everything() {
    let when = vec!["database is locked".to_string()];
    let output = "setup\nERROR: Database is locked, retry\n";
    assert_eq!(junit_verdict(&read(&[FAILED]), None, output, &when), broken("ERROR: Database is locked, retry"));
    assert_eq!(
        junit_verdict(&Err("x".to_string()), Some(0), output, &when),
        broken("ERROR: Database is locked, retry")
    );
}

#[test]
fn unreadable_results_are_broken_with_the_reason_even_on_exit_zero() {
    let unreadable = Err("the results file is empty".to_string());
    assert_eq!(junit_verdict(&unreadable, Some(0), "all good", &[]), broken("the results file is empty"));
}

#[test]
fn a_run_killed_by_a_signal_is_broken() {
    assert_eq!(junit_verdict(&read(&[PASSED]), None, "", &[]), broken("the run was killed by a signal"));
}

#[test]
fn a_failed_test_is_failed_even_on_exit_zero() {
    assert_eq!(junit_verdict(&read(&[PASSED, FAILED]), Some(0), "", &[]), Verdict::Failed);
}

#[test]
fn a_non_zero_exit_is_failed_even_with_all_passed() {
    assert_eq!(junit_verdict(&read(&[PASSED]), Some(1), "", &[]), Verdict::Failed);
}

#[test]
fn a_non_zero_exit_with_no_tests_is_failed() {
    assert_eq!(junit_verdict(&read(&[]), Some(2), "", &[]), Verdict::Failed);
}

#[test]
fn no_entries_or_only_skipped_is_no_tests() {
    assert_eq!(junit_verdict(&read(&[]), Some(0), "", &[]), Verdict::NoTests);
    assert_eq!(junit_verdict(&read(&[SKIPPED, SKIPPED]), Some(0), "", &[]), Verdict::NoTests);
}

#[test]
fn output_with_no_broken_when_phrase_is_not_broken() {
    let when = vec!["database is locked".to_string()];
    assert_eq!(junit_verdict(&read(&[PASSED]), Some(0), "test t0 ok\n", &when), Verdict::Proven);
}
