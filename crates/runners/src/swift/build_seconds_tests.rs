use super::build_seconds::build_seconds;
use crate::text::RunLog;
use super::fixtures::*;

#[test]
fn build_time_contract_reads_and_sums_swift_build_times() {
    let rerun = format!("{MIXED}\n{PASS}");
    let cases = [
        ("mixed", MIXED, Some(8.71)),
        ("pass", PASS, Some(46.31)),
        ("mixed verbose", MIXED_VERBOSE, Some(0.54)),
        ("no test lines", NO_TEST_LINES, Some(88.48)),
        ("empty test target", EMPTY, Some(26.83)),
        ("skips", SKIPS, Some(54.74)),
        ("parallel", PARALLEL, Some(1.16)),
        ("parallel pass", PARALLEL_PASS, Some(16.72)),
        ("pass verbose", PASS_VERBOSE, Some(0.63)),
        ("filter no match", FILTER_NO_MATCH, Some(0.73)),
        ("build failed", BUILD_FAILED, None),
        ("rerun", rerun.as_str(), Some(55.02)),
        ("empty output", "", None),
    ];
    for (case, output, want) in cases {
        match (build_seconds(&RunLog::text(output)), want) {
            (Some(got), Some(want)) => assert!((got - want).abs() < 1e-9, "{case}: got {got}, want {want}"),
            (got, want) => assert_eq!(got, want, "{case}"),
        }
    }
}
