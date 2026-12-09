use super::parse_event::parse_event;
use super::transcript::transcript;
use crate::text::RunLog;
use crate::{TestEntry, TestOutcome};

/// True when no test ran in a `go test` run, from its log and the `entries` `read_tests` reads from that log. A test
/// ran when one of its entries passed or failed: skipped tests did not run, so a run of only those ran nothing, and
/// the question is whether any test ran, so one empty package never outweighs one that ran. A count of packages is
/// not a count of tests: `ok` and `?` package lines say a package was built, not that a test in it ran. With `-json`
/// (any line is an event) every test that ended has an event, so the entries are the whole answer. Plain `go test`
/// without `-v` (no `=== RUN` line anywhere) prints no line for a test that passed, so there an `ok  \t<pkg>\t...`
/// line without `[no tests to run]` is the only sign a test ran in that package; a package of only skipped tests
/// cannot be told from one that ran there (use `-v` or `-json` for that). The log is read only when no entry passed
/// or failed: one pass that stops at its first event, then, for plain output, one pass over its transcript.
pub(crate) fn ran_no_tests(log: &RunLog<'_>, entries: &[TestEntry]) -> bool {
    if entries.iter().any(|entry| entry.outcome != TestOutcome::Skipped) {
        return false;
    }
    if log.lines().any(|line| parse_event(&line).is_some()) {
        return true;
    }
    let (mut verbose, mut ok_ran) = (false, false);
    for line in transcript(log) {
        verbose |= line.trim_start().starts_with("=== RUN");
        ok_ran |= line.starts_with("ok  \t") && !line.contains("[no tests to run]");
    }
    verbose || !ok_ran
}
