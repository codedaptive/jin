use receipts::{Outcome, Verdict};

use super::junit_verdict::junit_verdict;
use super::read_junit::read_junit;
use crate::text::RunLog;
use crate::{TestEntry, TestOutcome};

fn read(outcomes: &[TestOutcome]) -> Result<Vec<TestEntry>, String> {
    Ok(outcomes.iter().enumerate().map(|(i, &outcome)| TestEntry::new(format!("t{i}"), outcome)).collect())
}

fn outcome(verdict: Verdict, reason: &str, exit_code: Option<i32>) -> Outcome {
    Outcome { verdict, reason: reason.to_string(), exit_code }
}

/// `junit_verdict` with the run's log given as its text.
fn verdict_for(read: &Result<Vec<TestEntry>, String>, code: Option<i32>, log: &str, when: &[String]) -> Outcome {
    junit_verdict(read, code, &RunLog::text(log), when)
}

const PASSED: TestOutcome = TestOutcome::Passed;
const FAILED: TestOutcome = TestOutcome::Failed;
const SKIPPED: TestOutcome = TestOutcome::Skipped;

#[test]
fn passed_tests_and_exit_zero_are_proven() {
    assert_eq!(verdict_for(&read(&[PASSED, SKIPPED]), Some(0), "", &[]), outcome(Verdict::Proven, "", Some(0)));
}

#[test]
fn a_broken_when_line_wins_over_everything() {
    let when = vec!["database is locked".to_string()];
    let output = "setup\nERROR: Database is locked, retry\n";
    assert_eq!(
        verdict_for(&read(&[FAILED]), None, output, &when),
        outcome(Verdict::Broken, "ERROR: Database is locked, retry", None)
    );
    assert_eq!(
        verdict_for(&Err("x".to_string()), Some(0), output, &when),
        outcome(Verdict::Broken, "ERROR: Database is locked, retry", Some(0))
    );
}

#[test]
fn a_full_disk_line_is_broken_even_with_tests_passed_and_exit_zero() {
    assert_eq!(
        verdict_for(&read(&[PASSED]), Some(0), "test t0 ok\n  OSError: No space left on device\n", &[]),
        outcome(Verdict::Broken, "OSError: No space left on device", Some(0))
    );
}

#[test]
fn unreadable_results_are_broken_with_the_reason_even_on_exit_zero() {
    let unreadable = Err("the results file is empty".to_string());
    assert_eq!(
        verdict_for(&unreadable, Some(0), "all good", &[]),
        outcome(Verdict::Broken, "the results file is empty", Some(0))
    );
}

#[test]
fn a_run_killed_by_a_signal_is_broken() {
    assert_eq!(
        verdict_for(&read(&[PASSED]), None, "", &[]),
        outcome(Verdict::Broken, "the run was killed by a signal", None)
    );
}

#[test]
fn a_failed_test_is_failed_even_on_exit_zero() {
    assert_eq!(verdict_for(&read(&[PASSED, FAILED]), Some(0), "", &[]), outcome(Verdict::Failed, "", Some(0)));
}

#[test]
fn a_non_zero_exit_is_failed_even_with_all_passed() {
    assert_eq!(verdict_for(&read(&[PASSED]), Some(1), "", &[]), outcome(Verdict::Failed, "", Some(1)));
}

#[test]
fn a_non_zero_exit_with_no_tests_is_failed() {
    assert_eq!(verdict_for(&read(&[]), Some(2), "", &[]), outcome(Verdict::Failed, "", Some(2)));
}

#[test]
fn no_entries_or_only_skipped_is_no_tests() {
    assert_eq!(verdict_for(&read(&[]), Some(0), "", &[]), outcome(Verdict::NoTests, "", Some(0)));
    assert_eq!(verdict_for(&read(&[SKIPPED, SKIPPED]), Some(0), "", &[]), outcome(Verdict::NoTests, "", Some(0)));
}

#[test]
fn output_with_no_broken_when_phrase_is_not_broken() {
    let when = vec!["database is locked".to_string()];
    assert_eq!(
        verdict_for(&read(&[PASSED]), Some(0), "test t0 ok\n", &when),
        outcome(Verdict::Proven, "", Some(0))
    );
}

#[test]
fn pytest_xfails_count_with_the_skipped() {
    let only_xfail = r#"<testsuite><testcase classname="test_a" name="test_known"><skipped type="pytest.xfail" message="known" /></testcase></testsuite>"#;
    // (case, the results file's text, the verdict expected)
    let rows = [
        ("pass, skip, xfail and xpass", include_str!("testdata/pytest-skips.xml"), Verdict::Proven),
        ("only an xfail", only_xfail, Verdict::NoTests),
    ];
    for (case, xml, verdict) in rows {
        let results = read_junit(xml.as_bytes());
        assert_eq!(verdict_for(&results, Some(0), "", &[]), outcome(verdict, "", Some(0)), "{case}");
    }
}
