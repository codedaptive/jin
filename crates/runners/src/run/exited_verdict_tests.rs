use std::ffi::OsStr;
use std::io::{BufRead, Cursor};

use receipts::{Outcome, Verdict};

use super::exited_verdict::exited_verdict;
use super::reader::Reader;
use crate::text::RunLog;
use crate::{TestEntry, TestOutcome};

const CARGO_ONLY_IGNORED: &str = "\nrunning 2 tests\ntest ignored_one ... ignored\ntest ignored_two ... ignored\n\n\
test result: ok. 0 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n";

const CARGO_ONE_FAILED: &str = "\nrunning 2 tests\ntest adds ... ok\ntest subtracts ... FAILED\n\n\
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n";

const PASSING_XML: &str = "<testsuite tests=\"1\"><testcase name=\"passes\"/></testsuite>";

/// `exited_verdict` given `output` as its log, and the results file's text as an opened file, as `read_exited`
/// gives them.
fn verdict(
    reader: Reader,
    broken_when: &[String],
    code: i32,
    output: &str,
    results: Option<Result<String, String>>,
) -> (Outcome, Vec<TestEntry>) {
    let opened = results.map(|read| read.map(|text| -> Box<dyn BufRead> { Box::new(Cursor::new(text)) }));
    exited_verdict(reader, None, broken_when, Some(OsStr::new("/jin/cargo")), code, &RunLog::text(output), opened)
}

fn outcome(verdict: Verdict, reason: &str, exit_code: i32) -> Outcome {
    Outcome { verdict, reason: reason.to_string(), exit_code: Some(exit_code) }
}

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

const NEXTEST_RETRIED: &str = "    TRY 1 FAIL [   0.003s] k tests::flaky\n       RETRY 2/3 [         ] k tests::flaky\n\
    TRY 2 PASS [   0.002s] k tests::flaky\n";

const NEXTEST_FAILED_AND_RETRIED: &str = "        FAIL [   0.004s] k tests::broken\n\
    TRY 1 FAIL [   0.003s] k tests::flaky\n       RETRY 2/3 [         ] k tests::flaky\n\
    TRY 2 PASS [   0.002s] k tests::flaky\n";

const FLAKY_XML: &str = "<testsuite tests=\"1\"><testcase name=\"wobbles\">\
<flakyFailure message=\"boom\"/></testcase></testsuite>";

#[test]
fn a_test_the_tool_retried_to_a_pass_makes_a_proven_run_flaky() {
    let flaky = |name: &str, message: Option<&str>| TestEntry {
        flaky: true,
        message: message.map(str::to_string),
        ..TestEntry::new(name, TestOutcome::Passed)
    };
    let rows = [
        (
            "nextest retry pass",
            verdict(Reader::Cargo, &[], 0, NEXTEST_RETRIED, None),
            (outcome(Verdict::Flaky, "flaky: tests::flaky", 0), vec![flaky("tests::flaky", None)]),
        ),
        (
            "junit flakyFailure",
            verdict(Reader::Junit, &[], 0, "", Some(Ok(FLAKY_XML.to_string()))),
            (outcome(Verdict::Flaky, "flaky: wobbles", 0), vec![flaky("wobbles", Some("boom"))]),
        ),
        (
            "a failed run keeps its tool-retried entry flaky",
            verdict(Reader::Cargo, &[], 100, NEXTEST_FAILED_AND_RETRIED, None),
            (
                outcome(Verdict::Failed, "", 100),
                vec![TestEntry::new("tests::broken", TestOutcome::Failed), flaky("tests::flaky", None)],
            ),
        ),
    ];
    for (case, got, expected) in rows {
        assert_eq!(got, expected, "{case}");
    }
}

#[test]
fn a_command_keeps_its_exit_code_verdict_with_the_entries_its_runner_counted() {
    let counted = |broken_when: &[String], code: i32, output: &str| {
        exited_verdict(
            Reader::Command,
            Some(Reader::Cargo),
            broken_when,
            Some(OsStr::new("/jin/cargo")),
            code,
            &RunLog::text(output),
            None,
        )
    };
    let phrases = vec!["registry unreachable".to_string()];
    let read = || vec![TestEntry::new("adds", TestOutcome::Passed), TestEntry::new("subtracts", TestOutcome::Failed)];
    let rows = [
        ("failed tests, exit 0", counted(&[], 0, CARGO_ONE_FAILED), (outcome(Verdict::Proven, "", 0), read())),
        ("failed tests, exit 2", counted(&[], 2, CARGO_ONE_FAILED), (outcome(Verdict::Failed, "", 2), read())),
        ("no tests in the output", counted(&[], 0, "lint clean\n"), (outcome(Verdict::Proven, "", 0), vec![])),
        (
            "a broken_when phrase",
            counted(&phrases, 0, "fetch: registry unreachable\n"),
            (outcome(Verdict::Broken, "fetch: registry unreachable", 0), vec![]),
        ),
        (
            "offline text, exit 2",
            counted(&[], 2, "but --offline was specified\n"),
            (outcome(Verdict::Failed, "", 2), vec![]),
        ),
    ];
    for (case, got, expected) in rows {
        assert_eq!(got, expected, "{case}");
    }
}
