use receipts::Verdict;

use super::exited_verdict_test_outcome::outcome;
use super::exited_verdict_test_verdict::{verdict, CARGO_ONE_FAILED};
use super::reader::Reader;
use crate::{TestEntry, TestOutcome};

const CARGO_ONLY_IGNORED: &str = "\nrunning 2 tests\ntest ignored_one ... ignored\ntest ignored_two ... ignored\n\n\
test result: ok. 0 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n";

const PASSING_XML: &str = "<testsuite tests=\"1\"><testcase name=\"passes\"/></testsuite>";

#[test]
fn cargo_output_with_only_ignored_tests_is_no_tests_with_skipped_entries() {
    assert_eq!(
        verdict(Reader::Cargo, &[], 0, CARGO_ONLY_IGNORED, None),
        (
            outcome(Verdict::NoTests, "", 0),
            vec![
                TestEntry::new("ignored_one", TestOutcome::Skipped),
                TestEntry::new("ignored_two", TestOutcome::Skipped),
            ]
        )
    );
}

#[test]
fn cargo_output_with_a_failed_test_is_failed_with_each_entry() {
    assert_eq!(
        verdict(Reader::Cargo, &[], 101, CARGO_ONE_FAILED, None),
        (
            outcome(Verdict::Failed, "", 101),
            vec![TestEntry::new("adds", TestOutcome::Passed), TestEntry::new("subtracts", TestOutcome::Failed)]
        )
    );
}

#[test]
fn a_command_is_read_by_its_exit_code_with_no_entries() {
    assert_eq!(verdict(Reader::Command, &[], 0, "lint clean\n", None), (outcome(Verdict::Proven, "", 0), vec![]));
    assert_eq!(verdict(Reader::Command, &[], 2, "3 warnings\n", None), (outcome(Verdict::Failed, "", 2), vec![]));
}

#[test]
fn a_broken_when_phrase_breaks_a_command() {
    let phrases = vec!["registry unreachable".to_string()];
    assert_eq!(
        verdict(Reader::Command, &phrases, 0, "fetch: registry unreachable\n", None),
        (outcome(Verdict::Broken, "fetch: registry unreachable", 0), vec![])
    );
}

#[test]
fn junit_results_are_read_into_the_outcome_and_entries() {
    assert_eq!(
        verdict(Reader::Junit, &[], 0, "", Some(Ok(PASSING_XML.to_string()))),
        (outcome(Verdict::Proven, "", 0), vec![TestEntry::new("passes", TestOutcome::Passed)])
    );
}

#[test]
fn junit_results_that_could_not_be_read_are_broken_with_the_reason() {
    assert_eq!(
        verdict(Reader::Junit, &[], 0, "", Some(Err("the run wrote no results file at out.xml".to_string()))),
        (outcome(Verdict::Broken, "the run wrote no results file at out.xml", 0), vec![])
    );
}

#[test]
fn junit_with_no_results_read_is_broken() {
    assert_eq!(
        verdict(Reader::Junit, &[], 3, "", None),
        (outcome(Verdict::Broken, "no results file was read", 3), vec![])
    );
}

#[test]
fn junit_results_that_are_not_junit_are_broken() {
    assert_eq!(
        verdict(Reader::Junit, &[], 0, "", Some(Ok("   \n".to_string()))),
        (outcome(Verdict::Broken, "the results file is empty", 0), vec![])
    );
}
