// samples/passed.txt, failed_default.txt, no_test_files.txt and unhandled_error.txt are real recorded vitest 4.1.11
// or 4.1.12 output (colour codes kept); failed_suite.txt and startup_error.txt are written from vitest 4.1.12's reporter
// source, as is the skipped-only summary: no recorded log has those.

use receipts::{Outcome, Verdict};

use super::{read_tests, vitest_verdict};
use crate::text::RunLog;

const PASSED: &str = include_str!("samples/passed.txt");
const NO_TEST_FILES: &str = include_str!("samples/no_test_files.txt");
const ONLY_SKIPPED: &str = " Test Files  1 skipped (1)\n      Tests  4 skipped (4)\n";
const KILLED: &str = "the run was killed by a signal";
const ENOSPC: &str = "Error: ENOSPC: no space left on device, write";
const FAILED_LOAD: &str = "the build failed: FAIL  src/broken.test.ts [ src/broken.test.ts ] Error: Failed to load url \
                           ./missing (resolved id: ./missing) in /tmp/app/src/broken.test.ts. Does the file exist?; \
                           FAIL  |engine| src/parse.test.ts [ src/parse.test.ts ] SyntaxError: Unexpected token '}'";
const FAILED_START: &str = "the build failed: Error: Cannot find module 'vitest-plugin-missing'";

/// One case: its name, the output, the exit code, the check's `broken_when`, and the verdict and reason expected.
type Row<'a> = (&'a str, String, Option<i32>, &'a [String], Verdict, &'a str);

#[test]
fn the_outcome_of_a_finished_run() {
    use Verdict::{Broken, Failed, NoTests, Proven};
    let failed_default = include_str!("samples/failed_default.txt");
    let broken_when = ["refused the connection".to_string()];
    let failed_suite = include_str!("samples/failed_suite.txt");
    let rows: [Row; 16] = [
        ("a real pass", PASSED.into(), Some(0), &[], Proven, ""),
        ("a pass with a non-zero exit", PASSED.into(), Some(1), &[], Failed, ""),
        ("failed tests", failed_default.into(), Some(1), &[], Failed, ""),
        ("a failed test on exit 0", failed_default.into(), Some(0), &[], Failed, ""),
        ("a file that failed to load", failed_suite.into(), Some(1), &[], Failed, FAILED_LOAD),
        ("a failed load beside failed tests", format!("{failed_default}{failed_suite}"), Some(1), &[], Failed, FAILED_LOAD),
        ("a start that failed", include_str!("samples/startup_error.txt").into(), Some(1), &[], Failed, FAILED_START),
        ("an unhandled error", include_str!("samples/unhandled_error.txt").into(), Some(1), &[], Failed, ""),
        ("no test files found", NO_TEST_FILES.into(), Some(1), &[], NoTests, ""),
        ("only skipped tests", ONLY_SKIPPED.into(), Some(0), &[], NoTests, ""),
        ("only skipped, non-zero, no guard line", ONLY_SKIPPED.into(), Some(1), &[], Failed, ""),
        ("one part found no files, one ran", format!("{NO_TEST_FILES}{PASSED}"), Some(1), &[], Failed, ""),
        ("killed by a signal", PASSED.into(), None, &[], Broken, KILLED),
        ("a broken phrase", format!("{PASSED}{ENOSPC}\n"), Some(1), &[], Broken, ENOSPC),
        ("a broken phrase outranks failed tests", format!("{ENOSPC}\n{failed_default}"), Some(1), &[], Broken, ENOSPC),
        (
            "the check's broken_when",
            format!("{PASSED}fixture: database refused the connection\n"),
            Some(0),
            &broken_when,
            Broken,
            "fixture: database refused the connection",
        ),
    ];
    for (case, output, exit_code, broken_when, verdict, reason) in rows {
        let expected = Outcome { verdict, reason: reason.to_string(), exit_code };
        let log = RunLog::text(&output);
        assert_eq!(vitest_verdict(&log, exit_code, broken_when, &read_tests(&log)), expected, "{case}");
    }
}
