use super::fixtures::*;
use super::{ran_no_tests, read_tests};
use crate::text::RunLog;

#[test]
fn no_tests_ran_when_nothing_passed_or_failed() {
    let rows: &[(&str, &str, bool)] = &[
        ("only skipped tests, though swift testing's run counts one", SKIPS, true),
        ("a target with no tests", EMPTY, true),
        ("a filter that matched nothing", FILTER_NO_MATCH, true),
        ("a build that failed", BUILD_FAILED, true),
        ("tests passed and failed", MIXED, false),
        ("tests passed", PASS, false),
        ("parallel, a failure", PARALLEL, false),
        ("parallel, xctest gives nothing but swift testing passed", PARALLEL_PASS, false),
        ("an xctest summary alone", "\t Executed 2 tests, with 1 test skipped and 0 failures (0 unexpected)\n", false),
    ];
    for (label, output, expected) in rows {
        let log = RunLog::text(output);
        assert_eq!(ran_no_tests(&log, &read_tests(&log)), *expected, "{label}");
    }
}
