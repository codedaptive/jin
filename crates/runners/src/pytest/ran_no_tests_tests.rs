use super::recorded_runs::*;
use super::{ran_no_tests, read_tests};
use crate::text::RunLog;

#[test]
fn no_test_ran_only_when_no_part_ran_one() {
    // (case, the output, whether no test ran)
    let rows: Vec<(&str, String, bool)> = vec![
        ("rows that passed and failed", ROWS_VERBOSE.to_string(), false),
        ("-q passing", PASS_QUIET.to_string(), false),
        ("only skipped", SKIP_VERBOSE.to_string(), true),
        ("no test files", NO_TESTS.to_string(), true),
        ("only xfails ran nothing", XFAIL_DEFAULT.to_string(), true),
        ("an xfail beside a pass", XFAIL_BESIDE_PASS.to_string(), false),
        ("a collection error: collected is not ran, error is not ran", COLLECTION_ERROR.to_string(), true),
        ("pytest crashed before any test", INTERNAL_ERROR.to_string(), true),
        ("empty output", String::new(), true),
        ("an empty part then a part that ran", format!("{NO_TESTS}{PASS_VERBOSE}"), false),
        ("a part that ran then a skipped part", format!("{PASS_QUIET}{SKIP_VERBOSE}"), false),
        ("two empty parts", format!("{SKIP_VERBOSE}{NO_TESTS}"), true),
        ("a failed entry with no stats line", "FAILED test_a.py::test_x - boom\n".to_string(), false),
    ];
    for (case, output, expected) in rows {
        let log = RunLog::text(&output);
        assert_eq!(ran_no_tests(&log, &read_tests(&log)), expected, "{case}");
    }
}
