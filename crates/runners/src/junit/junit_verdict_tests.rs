use receipts::{Outcome, Verdict};

use super::junit_verdict::junit_verdict;
use crate::{TestEntry, TestOutcome};

fn read(outcomes: &[TestOutcome]) -> Result<Vec<TestEntry>, String> {
    Ok(outcomes.iter().enumerate().map(|(i, &outcome)| TestEntry::new(format!("t{i}"), outcome)).collect())
}

fn outcome(verdict: Verdict, reason: &str, exit_code: Option<i32>) -> Outcome {
    Outcome { verdict, reason: reason.to_string(), exit_code }
}

const PASSED: TestOutcome = TestOutcome::Passed;
const FAILED: TestOutcome = TestOutcome::Failed;
const SKIPPED: TestOutcome = TestOutcome::Skipped;

#[test]
fn passed_tests_and_exit_zero_are_proven() {
    assert_eq!(junit_verdict(&read(&[PASSED, SKIPPED]), Some(0), "", &[]), outcome(Verdict::Proven, "", Some(0)));
}

#[test]
fn a_broken_when_line_wins_over_everything() {
    let when = vec!["database is locked".to_string()];
    let output = "setup\nERROR: Database is locked, retry\n";
    assert_eq!(
        junit_verdict(&read(&[FAILED]), None, output, &when),
        outcome(Verdict::Broken, "ERROR: Database is locked, retry", None)
    );
    assert_eq!(
        junit_verdict(&Err("x".to_string()), Some(0), output, &when),
        outcome(Verdict::Broken, "ERROR: Database is locked, retry", Some(0))
    );
}

#[test]
fn unreadable_results_are_broken_with_the_reason_even_on_exit_zero() {
    let unreadable = Err("the results file is empty".to_string());
    assert_eq!(
        junit_verdict(&unreadable, Some(0), "all good", &[]),
        outcome(Verdict::Broken, "the results file is empty", Some(0))
    );
}

#[test]
fn a_run_killed_by_a_signal_is_broken() {
    assert_eq!(
        junit_verdict(&read(&[PASSED]), None, "", &[]),
        outcome(Verdict::Broken, "the run was killed by a signal", None)
    );
}

#[test]
fn a_failed_test_is_failed_even_on_exit_zero() {
    assert_eq!(junit_verdict(&read(&[PASSED, FAILED]), Some(0), "", &[]), outcome(Verdict::Failed, "", Some(0)));
}

#[test]
fn a_non_zero_exit_is_failed_even_with_all_passed() {
    assert_eq!(junit_verdict(&read(&[PASSED]), Some(1), "", &[]), outcome(Verdict::Failed, "", Some(1)));
}

#[test]
fn a_non_zero_exit_with_no_tests_is_failed() {
    assert_eq!(junit_verdict(&read(&[]), Some(2), "", &[]), outcome(Verdict::Failed, "", Some(2)));
}

#[test]
fn no_entries_or_only_skipped_is_no_tests() {
    assert_eq!(junit_verdict(&read(&[]), Some(0), "", &[]), outcome(Verdict::NoTests, "", Some(0)));
    assert_eq!(junit_verdict(&read(&[SKIPPED, SKIPPED]), Some(0), "", &[]), outcome(Verdict::NoTests, "", Some(0)));
}

#[test]
fn output_with_no_broken_when_phrase_is_not_broken() {
    let when = vec!["database is locked".to_string()];
    assert_eq!(
        junit_verdict(&read(&[PASSED]), Some(0), "test t0 ok\n", &when),
        outcome(Verdict::Proven, "", Some(0))
    );
}
