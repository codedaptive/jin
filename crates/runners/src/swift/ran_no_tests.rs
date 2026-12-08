use crate::text::RunLog;
use crate::{TestEntry, TestOutcome};

/// True when nothing in a `swift test` run's log, read line by line without colour, shows that a test ran: none of
/// the run's `entries` (`read_tests`) passed or failed, and no XCTest
/// summary `Executed N test(s), with K test(s) skipped and ...` counts more tests than it skipped (K is 0 when the
/// summary names no skips). Skipped tests did not run, so a run of only those ran nothing. Swift Testing's
/// `Test run with N tests ... passed` is not evidence: it counts skipped tests too. The rule asks whether any part
/// ran, so XCTest's `Executed 0 tests` never outweighs Swift Testing tests that passed, nor the reverse.
pub fn ran_no_tests(log: &RunLog<'_>, entries: &[TestEntry]) -> bool {
    let summary_ran = log.plain_lines().any(|line| xctest_summary_ran(&line));
    !summary_ran && entries.iter().all(|entry| entry.outcome == TestOutcome::Skipped)
}

/// `Executed 3 tests, with 1 test skipped and 1 failure (0 unexpected) in ...` with more tests than skips.
fn xctest_summary_ran(line: &str) -> bool {
    let Some((count, rest)) = line.trim().strip_prefix("Executed ").and_then(|rest| rest.split_once(' ')) else {
        return false;
    };
    let skipped = rest.split_once(", with ").and_then(|(_, with)| {
        let (skips, after) = with.split_once(' ')?;
        let named = after.starts_with("test skipped") || after.starts_with("tests skipped");
        named.then(|| skips.parse::<u64>().ok()).flatten()
    });
    count.parse::<u64>().is_ok_and(|count| count > skipped.unwrap_or(0))
}
