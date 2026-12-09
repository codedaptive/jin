use super::libtest_summary::libtest_summary;
use crate::text::RunLog;
use crate::{TestEntry, TestOutcome};

/// True when nothing in `log`, colour stripped, or in its `entries` (as `read_tests` reads them from that log) shows
/// that a test ran. A test ran when a libtest `test result:` line counts more than 0 passed or failed, a nextest
/// `Summary [...] N tests run:` line has N above 0, or a per-test line passed or failed. Lines that count files or
/// binaries (`Running unittests src/lib.rs`, `Starting 3 tests across 2 binaries`) are not evidence: they say what
/// was found, not what ran. Ignored and skipped tests did not run, so a run of only those ran nothing. The rule
/// asks whether any part ran, so one empty part (a binary with `running 0 tests`) never outweighs another part that
/// ran. The log is read only when every entry is skipped.
pub fn ran_no_tests(log: &RunLog<'_>, entries: &[TestEntry]) -> bool {
    entries.iter().all(|entry| entry.outcome == TestOutcome::Skipped)
        && !log.plain_lines().any(|line| {
            libtest_summary(&line).is_some_and(|(passed, failed)| passed + failed > 0) || nextest_summary_ran(&line)
        })
}

/// `Summary [   0.010s] 3 tests run: 2 passed, 1 failed` (or `1 test run:`) with a count above 0.
fn nextest_summary_ran(line: &str) -> bool {
    let Some(after) = line.trim().strip_prefix("Summary [").and_then(|rest| rest.split_once(']')) else {
        return false;
    };
    let Some((count, rest)) = after.1.trim_start().split_once(' ') else { return false };
    let run_count = rest.starts_with("tests run") || rest.starts_with("test run");
    run_count && count.parse::<u64>().is_ok_and(|count| count > 0)
}
