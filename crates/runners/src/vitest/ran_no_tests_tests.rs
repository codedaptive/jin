// samples/no_test_files.txt is real recorded vitest 4.1.11 output; samples/passed.txt and samples/unhandled_error.txt
// are real recorded 4.1.12 output (colour codes kept). The skipped, todo, `expected fail`-only and `no tests`
// summaries are written from the summary format vitest prints (`Tests  <n> <status> | ... (<total>)`, or `no tests`
// when it counted none) and from the rule's own cases: no recorded log has them. The digit-in-status and
// unparsable-count summaries are made-up malformed lines.

use super::{ran_no_tests, read_tests};
use crate::text::RunLog;

const PASSED: &str = include_str!("samples/passed.txt");
const NO_TEST_FILES: &str = include_str!("samples/no_test_files.txt");

#[test]
fn says_when_no_test_ran() {
    let rows = [
        ("only skipped and todo", " Test Files  2 skipped (2)\n      Tests  5 skipped | 1 todo (6)\n".to_string(), true),
        ("a passed file of skipped tests", " Test Files  1 passed (1)\n      Tests  3 skipped (3)\n".into(), true),
        ("no test files found", NO_TEST_FILES.into(), true),
        ("no tests counted", " Test Files  no tests\n      Tests  no tests\n".into(), true),
        ("only skipped verbose lines", " ↓ src/a.test.ts > a > waits\n □ src/a.test.ts > a > later\n".into(), true),
        ("a real pass", PASSED.into(), false),
        ("expected fail alone ran", "      Tests  2 expected fail | 1 skipped (3)\n".into(), false),
        ("a failed and expected-fail run", include_str!("samples/unhandled_error.txt").into(), false),
        ("a verbose pass with no summary", " ✓ src/a.test.ts > a > adds 1ms\n".into(), false),
        ("an empty part before a part that ran", format!("{NO_TEST_FILES}{PASSED}"), false),
        ("an empty part after a part that ran", format!("{PASSED}{NO_TEST_FILES}"), false),
        ("a count outside a summary line", "note: Tests 5 passed elsewhere\n".into(), true),
        ("a status word with a digit", "      Tests  2 pass3d | 1 failed (3)\n".into(), true),
        ("an unparsable count", "      Tests  x passed | 1 failed (3)\n".into(), true),
    ];
    for (case, output, expected) in rows {
        let log = RunLog::text(&output);
        assert_eq!(ran_no_tests(&log, &read_tests(&log)), expected, "{case}");
    }
}
