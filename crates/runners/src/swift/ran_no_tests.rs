use super::read_tests::read_tests;
use crate::text::strip_colour;
use crate::TestOutcome;

/// True when nothing in `output`, colour stripped, shows that a test ran: no entry passed or failed, and no XCTest
/// summary `Executed N test(s), with K test(s) skipped and ...` counts more tests than it skipped (K is 0 when the
/// summary names no skips). Skipped tests did not run, so a run of only those ran nothing. Swift Testing's
/// `Test run with N tests ... passed` is not evidence: it counts skipped tests too. The rule asks whether any part
/// ran, so XCTest's `Executed 0 tests` never outweighs Swift Testing tests that passed, nor the reverse.
pub fn ran_no_tests(output: &str) -> bool {
    let plain = strip_colour(output);
    let summary_ran = plain.lines().any(xctest_summary_ran);
    !summary_ran && read_tests(&plain).iter().all(|entry| entry.outcome == TestOutcome::Skipped)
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
