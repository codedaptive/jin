use super::read_tests;
use super::stats_counts::stats_counts;
use crate::TestOutcome;

/// The stats-line counts that mean a test ran. `error` is not one (a collection error ran nothing); `skipped`,
/// `xfailed` (an expected failure counts with the skipped), `deselected` and `warnings` never are.
const RAN: &[&str] = &["passed", "failed", "xpassed"];

/// True when nothing in pytest `output`, colour stripped, shows that a test ran: no stats line counts more than 0
/// passed, failed or xpassed, and every entry `read_tests` finds is skipped (an xfail is). `collected 3 items`
/// counts what was found, not what ran, so it is not evidence; a run of only skipped or xfailed tests ran nothing.
/// The rule asks whether any part ran, so in a run that calls pytest twice one empty part (`no tests ran`,
/// `3 skipped`) never outweighs another part that ran.
pub fn ran_no_tests(output: &str) -> bool {
    let counted = stats_counts(output).iter().any(|(count, word)| *count > 0 && RAN.contains(&word.as_str()));
    !counted && read_tests(output).iter().all(|entry| entry.outcome == TestOutcome::Skipped)
}
