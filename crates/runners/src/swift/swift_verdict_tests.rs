use receipts::{Outcome, Verdict};

use super::fixtures::*;
use super::{read_tests, swift_verdict};
use crate::text::RunLog;

use Verdict::{Broken, Failed, NoTests, Proven};

/// A case: its label, the output, exit code and `broken_when`, and the verdict and reason expected.
type Row<'a> = (&'a str, &'a str, Option<i32>, &'a [&'a str], Verdict, &'a str);

const WAITING: &str = "Another instance of SwiftPM is already running using '/src/.build', waiting until that \
process has finished execution...";
const REASON: &str = "the output has none of the lines the swift runner reads: XCTest's 'Executed N tests', \
Swift Testing's 'Test run with N tests' or 'No matching test cases were run'";

#[test]
fn gives_each_run_its_verdict() {
    let waiting = format!("{WAITING}\n{PASS}");
    let refused = format!("{PASS}fixture: database refused the connection\n");
    let rows: &[Row] = &[
        ("tests failed", MIXED, Some(1), &[], Failed, ""),
        ("tests failed, verbose", MIXED_VERBOSE, Some(1), &[], Failed, ""),
        ("a failed test on exit 0", MIXED, Some(0), &[], Failed, ""),
        ("build failed", BUILD_FAILED, Some(1), &[], Failed,
            "the build failed: /private/tmp/tensile-swift-capture.JF7S/ok/Tests/ArithTests/XCArithTests.swift:4:43: \
error: use of 'add' refers to instance method rather than global function 'add' in module 'Arith'; \
/private/tmp/tensile-swift-capture.JF7S/ok/Tests/ArithTests/XCArithTests.swift:5:42: \
error: use of 'add' refers to instance method rather than global function 'add' in module 'Arith'"),
        ("all passed", PASS, Some(0), &[], Proven, ""),
        ("all passed, verbose", PASS_VERBOSE, Some(0), &[], Proven, ""),
        ("passed but exited 1", PASS, Some(1), &[], Failed, ""),
        ("only skipped", SKIPS, Some(0), &[], NoTests, ""),
        ("no tests", EMPTY, Some(0), &[], NoTests, ""),
        ("no filter match", FILTER_NO_MATCH, Some(0), &[], NoTests, ""),
        ("no line the reader knows", NO_TEST_LINES, Some(0), &[], Broken, REASON),
        ("parallel, a failure", PARALLEL, Some(1), &[], Failed, ""),
        ("parallel, all passed", PARALLEL_PASS, Some(0), &[], Proven, ""),
        ("swiftpm waited on another", &waiting, Some(0), &[], Broken, WAITING),
        ("the check's broken_when", &refused, Some(0), &["refused the connection"], Broken,
            "fixture: database refused the connection"),
        ("killed by a signal", PASS, None, &[], Broken, "the run was killed by a signal"),
    ];
    for (label, output, exit_code, broken_when, verdict, reason) in rows {
        let broken_when: Vec<String> = broken_when.iter().map(|phrase| phrase.to_string()).collect();
        let expected = Outcome { verdict: *verdict, reason: reason.to_string(), exit_code: *exit_code };
        let log = RunLog::text(output);
        assert_eq!(swift_verdict(&log, *exit_code, &broken_when, &read_tests(&log)), expected, "{label}");
    }
}
