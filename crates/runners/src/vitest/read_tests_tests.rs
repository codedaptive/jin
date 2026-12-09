// samples/failed_default.txt is real recorded vitest 4.1.11 output (default reporter, colour codes kept; local
// paths shortened to /tmp): passing and failing per-file lines, three failing it.each rows of one test and one
// other failure under `Failed Tests 9` (an excerpt of the nine). samples/verbose.txt and samples/failed_suite.txt are
// written from vitest 4.1.12's reporter source (VerboseReporter, printErrorsSummary): no recorded vitest 4 log has the
// verbose reporter or a file that failed to load. The merged-error rows are written from printTaskErrors, which
// prints one error under the FAIL lines of every test that threw the same error. samples/verbose_v5.txt is real
// recorded vitest 5.1.1 output (`CI=1 vitest run --globals --reporter=verbose`, no colour since its output was not a
// terminal; its throwaway folder's path kept): one passing, one failing, one it.skip and one it.todo test in a
// describe, the verbose lines followed by the `Failed Tests` section. samples/yarn_verbose_v5.txt is real yarn
// 1.22.22 output around a replay of verbose_v5.txt.

use super::read_tests;
use crate::text::RunLog;
use crate::{TestEntry, TestOutcome};

const DRIFT: &str = "__tests__/cli-line-drift.test.ts > callers, callees and impact flag files edited since the last \
                     index (#3260) > ";
const NOT_GIT: &str = "is not in a git repository, and codegraph indexes only git worktrees and the folders opted in \
                       to indexing, so it has no index to query or build there. Use a path inside a git repository, \
                       opt a folder outside git in once with `codegraph init <dir> --no-git`, or use your built-in \
                       tools (Read/Grep/Glob) for this code.";
// Written in the verbose reporter's form, as samples/verbose.txt's retry line is: a pass and a failure each retried.
const RETRIED: &str = " ✓ src/a.test.ts > a > settles 3ms (retry x1)\n × src/a.test.ts > a > breaks 5ms (retry x2)\n   \
                       → expected 1 to be 2\n";
const MERGED: &str = "\n⎯⎯⎯⎯⎯⎯⎯ Failed Tests 2 ⎯⎯⎯⎯⎯⎯⎯\n\n FAIL  src/a.test.ts > a > one\n FAIL  src/a.test.ts > a > two\n\
                      Error: fixture missing\n ❯ src/a.test.ts:3:9\n\n⎯⎯⎯⎯⎯⎯⎯[1/2]⎯\n";

fn entry(name: &str, outcome: TestOutcome, place: Option<&str>, message: Option<&str>) -> TestEntry {
    TestEntry {
        name: name.to_string(),
        outcome,
        place: place.map(Into::into),
        message: message.map(Into::into),
        flaky: false,
    }
}

#[test]
fn one_entry_per_test_and_row() {
    use TestOutcome::{Failed, Passed, Skipped};
    let sum = |test: &str| format!("src/sum.test.ts > sum > {test}");
    let drift = |row: &str, dir: &str| {
        let message = format!("AssertionError: ✗ /tmp/codegraph-line-drift-{dir}/project {NOT_GIT}");
        entry(&format!("{DRIFT}{row}"), Failed, Some("__tests__/cli-line-drift.test.ts:80:38"), Some(&message))
    };
    let rows: [(&str, &str, Vec<TestEntry>); 7] = [
        (
            "verbose reporter, recorded vitest 5",
            include_str!("samples/verbose_v5.txt"),
            vec![
                entry(&sum("adds 1 + 2 = 3"), Passed, None, None),
                entry(
                    &sum("subtracts"),
                    Failed,
                    Some("src/sum.test.ts:6:19"),
                    Some("expected 1 to be 2 // Object.is equality"),
                ),
                entry(&sum("divides"), Skipped, None, None),
                entry(&sum("multiplies"), Skipped, None, None),
            ],
        ),
        (
            "verbose reporter through yarn",
            include_str!("samples/yarn_verbose_v5.txt"),
            vec![
                entry(&sum("adds 1 + 2 = 3"), Passed, None, None),
                entry(
                    &sum("subtracts"),
                    Failed,
                    Some("src/sum.test.ts:6:19"),
                    Some("expected 1 to be 2 // Object.is equality"),
                ),
                entry(&sum("divides"), Skipped, None, None),
                entry(&sum("multiplies"), Skipped, None, None),
            ],
        ),
        (
            "verbose reporter",
            include_str!("samples/verbose.txt"),
            vec![
                entry(&sum("adds 1 + 2 = 3"), Passed, None, None),
                entry(&sum("adds 2 + 2 = 4"), Passed, None, None),
                TestEntry { flaky: true, ..entry("src/clock.test.ts > clock > waits 5ms", Passed, None, None) },
                entry(
                    &sum("subtracts"),
                    Failed,
                    Some("src/sum.test.ts:9:20"),
                    Some("expected 1 to be 2 // Object.is equality"),
                ),
                entry(&sum("divides"), Skipped, None, None),
                entry(&sum("multiplies"), Skipped, None, None),
                entry("src/types.test-d.ts > types > infers", Passed, None, None),
            ],
        ),
        (
            "default reporter, recorded",
            include_str!("samples/failed_default.txt"),
            vec![
                drift("`callers` says nothing about a file nobody touched", "GGMDxT"),
                drift("`callees` says nothing about a file nobody touched", "kCr5nh"),
                drift("`impact` says nothing about a file nobody touched", "9zgG0X"),
                entry(
                    "__tests__/parse-deadline.test.ts > the CLI finishes with a file whose parse never ends (#3274) > \
                     init, index and sync exit on their own (wasm)",
                    Failed,
                    Some("__tests__/parse-deadline.test.ts:143:40"),
                    Some("AssertionError: expected 1 to be +0 // Object.is equality"),
                ),
            ],
        ),
        ("files that failed to load name no test", include_str!("samples/failed_suite.txt"), vec![]),
        (
            "the retry mark: a pass is flaky, a failure is not",
            RETRIED,
            vec![
                TestEntry { flaky: true, ..entry("src/a.test.ts > a > settles", Passed, None, None) },
                entry("src/a.test.ts > a > breaks", Failed, None, Some("expected 1 to be 2")),
            ],
        ),
        (
            "one error under two FAIL lines",
            MERGED,
            vec![
                entry("src/a.test.ts > a > one", Failed, Some("src/a.test.ts:3:9"), Some("Error: fixture missing")),
                entry("src/a.test.ts > a > two", Failed, Some("src/a.test.ts:3:9"), Some("Error: fixture missing")),
            ],
        ),
    ];
    for (case, output, expected) in rows {
        assert_eq!(read_tests(&RunLog::text(output)), expected, "{case}");
    }
}
