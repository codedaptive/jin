use std::ffi::OsStr;

use receipts::Verdict;

use super::exited_verdict::exited_verdict;
use super::exited_verdict_test_outcome::outcome;
use super::exited_verdict_test_verdict::{verdict, CARGO_ONE_FAILED};
use super::reader::Reader;
use crate::text::RunLog;
use crate::{TestEntry, TestOutcome};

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
            false,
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
