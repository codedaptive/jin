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
    let log = RunLog::text(output);
    exited_verdict(reader, None, broken_when, Some(OsStr::new("/jin/cargo")), code, &log, opened, false)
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

const CARGO_BACKSLASH_PANIC: &str = "\nrunning 1 test\ntest tests::subtracts ... FAILED\n\nfailures:\n\n\
---- tests::subtracts stdout ----\nthread 'tests::subtracts' panicked at src\\lib.rs:5:9:\n\
cannot open C:\\tmp\\x\n\nfailures:\n    tests::subtracts\n\n\
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n";

const NEXTEST_BACKSLASH_RETRIED: &str = "    TRY 1 FAIL [   0.003s] k tests::flaky\n\
--- TRY 1 STDERR:        k tests::flaky ---\nthread 'tests::flaky' panicked at src\\lib.rs:7:9:\nboom\n\n\
       RETRY 2/3 [         ] k tests::flaky\n    TRY 2 PASS [   0.002s] k tests::flaky\n";

const CARGO_TWO_BACKSLASH_PANICS: &str = "\nrunning 2 tests\ntest tests::opens ... FAILED\n\
test tests::reads ... FAILED\n\nfailures:\n\n\
---- tests::opens stdout ----\nthread 'tests::opens' panicked at src\\open.rs:3:5:\nno file D:\\a\n\n\
---- tests::reads stdout ----\nthread 'tests::reads' panicked at tests\\read.rs:8:9:\nno file D:\\b\n\n\
failures:\n    tests::opens\n    tests::reads\n\n\
test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n";

/// `go test -v`: go's `t.Error` prints only the file's base name, so a real go place holds no `\`; this row gives the
/// reader a `\` path anyway, and the reader takes any name without whitespace.
const GO_BACKSLASH_FAIL: &str = "=== RUN   TestOpen\n    pkg\\a_test.go:12: want C:\\tmp\\x\n\
--- FAIL: TestOpen (0.00s)\nFAIL\nFAIL\texample.com/m/pkg\t0.087s\nFAIL\n";

const SWIFT_TESTING_BACKSLASH: &str = "◇ Test opens() started.\n\
✘ Test opens() recorded an issue at Tests\\ATests\\a.swift:7:3: Expectation failed: path == \"C:\\x\"\n\
✘ Test opens() failed after 0.001 seconds with 1 issue.\n\
✘ Test run with 1 test failed after 0.001 seconds with 1 issue.\n";

/// XCTest's place has no column: a `<path>:<line>:<col>: error: ` line is a compiler error, a failed build.
const XCTEST_BACKSLASH: &str = "Test Case 'ATests.testOpens' started at 2026-11-21 14:22:39.246\n\
Tests\\ATests\\a.swift:7: error: ATests.testOpens : XCTAssertEqual failed: (\"C:\\x\")\n\
Test Case 'ATests.testOpens' failed (0.003 seconds)\n\
Executed 1 test, with 1 failure (0 unexpected) in 0.003 (0.003) seconds\n";

const VITEST_BACKSLASH: &str = "\n⎯⎯⎯⎯⎯⎯⎯ Failed Tests 1 ⎯⎯⎯⎯⎯⎯⎯\n\n FAIL  src\\sum.test.ts > sum > opens\n\
AssertionError: expected 'C:\\tmp' to be 'C:\\x'\n ❯ src\\sum.test.ts:4:13\n\n⎯⎯⎯⎯⎯⎯[1/1]⎯\n";

const VITEST_BACKSLASH_FRAME: &str = "\n⎯⎯⎯⎯⎯⎯⎯ Failed Tests 1 ⎯⎯⎯⎯⎯⎯⎯\n\n FAIL  src\\load.test.ts > load > reads\n\
Error: cannot read C:\\app\\config\n ❯ loadAndTransform node_modules\\vite\\dist\\config.js:26062:33\n\n\
⎯⎯⎯⎯⎯⎯[1/1]⎯\n";

const JUNIT_BACKSLASH_FAILURE: &str = "<testsuite tests=\"1\">\
<testcase classname=\"A\" name=\"opens\" file=\"src\\test\\A.java\" line=\"42\">\
<failure message=\"cannot open C:\\tmp\\x\"/></testcase></testsuite>";

const JUNIT_BACKSLASH_FLAKY: &str = "<testsuite tests=\"1\">\
<testcase classname=\"B\" name=\"wobbles\" file=\"src\\test\\B.java\" line=\"9\">\
<flakyFailure message=\"lost C:\\tmp\\y\"/></testcase></testsuite>";

#[test]
fn slashes_turn_each_backslash_in_an_entrys_place_into_a_slash() {
    let read = |reader: Reader, counted: Option<Reader>, code: i32, output: &str, results: Option<&str>, slashes| {
        let log = RunLog::text(output);
        let opened = results.map(|text| -> Result<Box<dyn BufRead>, String> {
            Ok(Box::new(Cursor::new(text.to_string())))
        });
        exited_verdict(reader, counted, &[], Some(OsStr::new("/jin/cargo")), code, &log, opened, slashes)
    };
    let failed = |place: &str| TestEntry {
        place: Some(place.to_string()),
        message: Some(r"cannot open C:\tmp\x".to_string()),
        ..TestEntry::new("tests::subtracts", TestOutcome::Failed)
    };
    let flaky = TestEntry {
        place: Some("src/lib.rs:7:9".to_string()),
        message: Some("boom".to_string()),
        flaky: true,
        ..TestEntry::new("tests::flaky", TestOutcome::Passed)
    };
    let rows = [
        (
            "cargo, slashes",
            read(Reader::Cargo, None, 101, CARGO_BACKSLASH_PANIC, None, true),
            (outcome(Verdict::Failed, "", 101), vec![failed("src/lib.rs:5:9")]),
        ),
        (
            "cargo, no slashes",
            read(Reader::Cargo, None, 101, CARGO_BACKSLASH_PANIC, None, false),
            (outcome(Verdict::Failed, "", 101), vec![failed(r"src\lib.rs:5:9")]),
        ),
        (
            "a command counted by cargo, slashes",
            read(Reader::Command, Some(Reader::Cargo), 101, CARGO_BACKSLASH_PANIC, None, true),
            (outcome(Verdict::Failed, "", 101), vec![failed("src/lib.rs:5:9")]),
        ),
        (
            "a flaky entry keeps its first try's place, slashes",
            read(Reader::Cargo, None, 0, NEXTEST_BACKSLASH_RETRIED, None, true),
            (outcome(Verdict::Flaky, "flaky: tests::flaky", 0), vec![flaky]),
        ),
    ];
    for (case, got, expected) in rows {
        assert_eq!(got, expected, "{case}");
    }
    let placed = |name: &str, outcome: TestOutcome, place: &str, message: &str| TestEntry {
        place: Some(place.to_string()),
        message: Some(message.to_string()),
        ..TestEntry::new(name, outcome)
    };
    let fails = |name: &str, place: &str, message: &str| placed(name, TestOutcome::Failed, place, message);
    let swift_testing = |place: &str| vec![fails("opens()", place, r#"Expectation failed: path == "C:\x""#)];
    let xctest = |place: &str| vec![fails("ATests/testOpens", place, r#"XCTAssertEqual failed: ("C:\x")"#)];
    let vitest = |place: &str| {
        vec![fails(r"src\sum.test.ts > sum > opens", place, r"AssertionError: expected 'C:\tmp' to be 'C:\x'")]
    };
    let frame = |place: &str| {
        vec![fails(r"src\load.test.ts > load > reads", place, r"Error: cannot read C:\app\config")]
    };
    let junit_flaky = |place: &str| {
        vec![TestEntry { flaky: true, ..placed("B.wobbles", TestOutcome::Passed, place, r"lost C:\tmp\y") }]
    };
    let cargo_two = |opens: &str, reads: &str| {
        vec![fails("tests::opens", opens, r"no file D:\a"), fails("tests::reads", reads, r"no file D:\b")]
    };
    // (case, reader, exit code, log, results file, outcome, entries with slashes, entries without)
    let pairs = [
        (
            "go",
            Reader::Go,
            1,
            GO_BACKSLASH_FAIL,
            None,
            outcome(Verdict::Failed, "", 1),
            vec![fails("TestOpen", "pkg/a_test.go:12", r"want C:\tmp\x")],
            vec![fails("TestOpen", r"pkg\a_test.go:12", r"want C:\tmp\x")],
        ),
        (
            "swift testing",
            Reader::Swift,
            1,
            SWIFT_TESTING_BACKSLASH,
            None,
            outcome(Verdict::Failed, "", 1),
            swift_testing("Tests/ATests/a.swift:7:3"),
            swift_testing(r"Tests\ATests\a.swift:7:3"),
        ),
        (
            "xctest",
            Reader::Swift,
            1,
            XCTEST_BACKSLASH,
            None,
            outcome(Verdict::Failed, "", 1),
            xctest("Tests/ATests/a.swift:7"),
            xctest(r"Tests\ATests\a.swift:7"),
        ),
        (
            "vitest",
            Reader::Vitest,
            1,
            VITEST_BACKSLASH,
            None,
            outcome(Verdict::Failed, "", 1),
            vitest("src/sum.test.ts:4:13"),
            vitest(r"src\sum.test.ts:4:13"),
        ),
        (
            "vitest, a place after a function name",
            Reader::Vitest,
            1,
            VITEST_BACKSLASH_FRAME,
            None,
            outcome(Verdict::Failed, "", 1),
            frame("loadAndTransform node_modules/vite/dist/config.js:26062:33"),
            frame(r"loadAndTransform node_modules\vite\dist\config.js:26062:33"),
        ),
        (
            "junit failure",
            Reader::Junit,
            1,
            "",
            Some(JUNIT_BACKSLASH_FAILURE),
            outcome(Verdict::Failed, "", 1),
            vec![fails("A.opens", "src/test/A.java:42", r"cannot open C:\tmp\x")],
            vec![fails("A.opens", r"src\test\A.java:42", r"cannot open C:\tmp\x")],
        ),
        (
            "junit flakyFailure",
            Reader::Junit,
            0,
            "",
            Some(JUNIT_BACKSLASH_FLAKY),
            outcome(Verdict::Flaky, "flaky: B.wobbles", 0),
            junit_flaky("src/test/B.java:9"),
            junit_flaky(r"src\test\B.java:9"),
        ),
        (
            "cargo, two failed tests",
            Reader::Cargo,
            101,
            CARGO_TWO_BACKSLASH_PANICS,
            None,
            outcome(Verdict::Failed, "", 101),
            cargo_two("src/open.rs:3:5", "tests/read.rs:8:9"),
            cargo_two(r"src\open.rs:3:5", r"tests\read.rs:8:9"),
        ),
    ];
    for (case, reader, code, output, results, expected, on, off) in pairs {
        assert_eq!(read(reader, None, code, output, results, true), (expected.clone(), on), "{case}, slashes");
        assert_eq!(read(reader, None, code, output, results, false), (expected, off), "{case}, no slashes");
    }
}
