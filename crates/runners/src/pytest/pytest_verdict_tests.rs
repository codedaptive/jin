use receipts::{Outcome, Verdict};

use super::recorded_runs::*;
use super::{pytest_verdict, read_tests};
use crate::text::RunLog;

const MISSING_MODULE: &str =
    "the build failed: ERROR test_b.py - ModuleNotFoundError: No module named 'tensile_no_such_module'";
const TWO_ERRORS: &str = "the build failed: ERROR test_b.py - ModuleNotFoundError: No module named \
    'tensile_no_such_module'; ERROR test_c.py - SyntaxError: invalid syntax";

/// A row: its case, the output, the exit code, the check's `broken_when`, the verdict and the reason expected.
type Row<'a> = (&'a str, String, i32, &'a [String], Verdict, &'a str);

#[test]
fn the_first_rule_that_applies_gives_the_verdict() {
    let none: &[String] = &[];
    let fixture_down = vec!["refused the connection".to_string()];
    let with_refusal = format!("{PASS_VERBOSE}fixture: database refused the connection\n");
    let rows: Vec<Row> = vec![
        ("all passed", PASS_VERBOSE.to_string(), 0, none, Verdict::Proven, ""),
        ("-q all passed", PASS_QUIET.to_string(), 0, none, Verdict::Proven, ""),
        ("a failing row", ROWS_VERBOSE.to_string(), 1, none, Verdict::Failed, ""),
        ("a failing row, no -v", ROWS_DEFAULT.to_string(), 1, none, Verdict::Failed, ""),
        ("a failed count with no test named, exit 0", "3 passed, 1 failed in 0.1s\n".to_string(), 0, none, Verdict::Failed, ""),
        ("a setup error", SETUP_ERROR_VERBOSE.to_string(), 1, none, Verdict::Failed, ""),
        ("a teardown error", TEARDOWN_ERROR_VERBOSE.to_string(), 1, none, Verdict::Failed, ""),
        ("a strict xpass", "FAILED test_a.py::test_xp - [XPASS(strict)] odd\n1 failed in 0.10s\n".to_string(), 1, none, Verdict::Failed, ""),
        ("a collection error, exit 2", COLLECTION_ERROR.to_string(), 2, none, Verdict::Failed, MISSING_MODULE),
        ("collection errors beside a pass, exit 1", COLLECTION_ERRORS_CONTINUED.to_string(), 1, none, Verdict::Failed, TWO_ERRORS),
        ("a collection error beside a failed test", format!("{COLLECTION_ERROR}{ROWS_DEFAULT}"), 1, none, Verdict::Failed, MISSING_MODULE),
        ("collection error lines on exit 0 are not read", COLLECTION_ERROR.to_string(), 0, none, Verdict::NoTests, ""),
        ("no test files, exit 5", NO_TESTS.to_string(), 5, none, Verdict::NoTests, ""),
        ("only skips, exit 0", SKIP_VERBOSE.to_string(), 0, none, Verdict::NoTests, ""),
        ("only xfails, exit 0", XFAIL_DEFAULT.to_string(), 0, none, Verdict::NoTests, ""),
        ("an xfail beside a pass, exit 0", XFAIL_BESIDE_PASS.to_string(), 0, none, Verdict::Proven, ""),
        ("all passed but exit 1", PASS_VERBOSE.to_string(), 1, none, Verdict::Failed, ""),
        ("exit 5 after a test ran", PASS_VERBOSE.to_string(), 5, none, Verdict::Failed, ""),
        ("nothing ran but exit 4", NO_TESTS.to_string(), 4, none, Verdict::Failed, ""),
        (
            "pytest crashed, exit 3",
            INTERNAL_ERROR.to_string(),
            3,
            none,
            Verdict::Broken,
            "INTERNALERROR> Traceback (most recent call last):",
        ),
        ("the check's broken_when", with_refusal, 0, fixture_down.as_slice(), Verdict::Broken, "fixture: database refused the connection"),
    ];
    for (case, output, code, broken_when, verdict, reason) in rows {
        let expected = Outcome { verdict, reason: reason.to_string(), exit_code: Some(code) };
        let log = RunLog::text(&output);
        assert_eq!(pytest_verdict(&log, code, broken_when, &read_tests(&log)), expected, "{case}");
    }
}
