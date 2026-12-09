use super::stats_counts::stats_counts;
use crate::text::RunLog;
use crate::{TestEntry, TestOutcome};

/// The stats-line counts that mean a test ran. `error` is not one (a collection error ran nothing); `skipped`,
/// `xfailed` (an expected failure counts with the skipped), `deselected` and `warnings` never are.
const RAN: &[&str] = &["passed", "failed", "xpassed"];

/// True when nothing in a pytest run's log, read line by line without colour, shows that a test ran: no stats line
/// counts more than 0 passed, failed or xpassed, and every one of the run's `entries` (`read_tests`) is skipped (an
/// xfail is). `collected 3 items`
/// counts what was found, not what ran, so it is not evidence; a run of only skipped or xfailed tests ran nothing.
/// The rule asks whether any part ran, so in a run that calls pytest twice one empty part (`no tests ran`,
/// `3 skipped`) never outweighs another part that ran.
pub fn ran_no_tests(log: &RunLog<'_>, entries: &[TestEntry]) -> bool {
    let counted = stats_counts(log).iter().any(|(count, word)| *count > 0 && RAN.contains(&word.as_str()));
    !counted && entries.iter().all(|entry| entry.outcome == TestOutcome::Skipped)
}
