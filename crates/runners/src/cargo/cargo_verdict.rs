use std::ffi::OsStr;

use receipts::{Outcome, Verdict};

use super::libtest_summary::libtest_summary;
use super::offline_cold_cache::offline_cold_cache;
use super::unread_results::unread_results;
use super::{build_errors, ran_no_tests, BROKEN_PHRASES};
use crate::broken::find_broken;
use crate::text::RunLog;
use crate::{TestEntry, TestOutcome};

/// The outcome of a cargo check's finished run, from its log, the test entries `read_tests` reads from that log, and
/// its exit code (spec s9, s10). The first that applies: a line with one of cargo's broken phrases, a full-disk line
/// (`find_broken`'s) or the check's `broken_when` is `broken`, that line the reason; a run killed by a signal
/// (`exit_code` None) is `broken`; a run with a gap between libtest's summary and the per-test results read
/// (`unread_results`) in which any libtest summary counts a failed test is `broken`, the reason naming each gap.
/// Otherwise the gap's text, or nothing, is the reason of the branch that applies next: a build that failed is
/// `failed`, its reason `the build failed: ` and the first errors `build_errors` reads, joined by `; ` on one line,
/// then `; ` and the gap's text when there is a gap; it is checked before failed tests since a failed build leaves its
/// tests unrun, and read only on an exit code other than 0, since cargo cannot finish a failed build with 0 and a
/// passing test may print an `error[E...]` line; a failed entry is `failed` whatever the exit code; an exit code other
/// than 0 is `failed`, except a run in which no test ran and nextest's own no-tests guard printed `error: no tests to
/// run` (spec s20 item 8: only skipped tests is `no tests`); a run in which no test ran is `no tests`; anything else is
/// `proven`. Last, a `failed` or `broken` outcome whose log shows cargo was offline is `broken` (`offline_cold_cache`),
/// its reason ending with how to fill `cargo_home`, the cargo home the run used, or saying none of `CARGO_HOME`, `HOME`
/// and `USERPROFILE` is set. The outcome carries `exit_code` as given. `hung` is decided by `run_check`, which knows it
/// stopped the run; `not available` by `run_check` for a tool missing before the run, and by `read_exited`
/// (`cannot_execute`) for an exited run naming a program outside the repository. This reads only a run that ended, and
/// `read_exited` then lets `cannot_execute` replace a non-zero exit's outcome for exit 126 or 127, or when the log has
/// cargo's `could not execute process` or exit status 126 line, unless a broken phrase broke the run. Each rule that
/// reads the log does so in a pass of its own, line by line.
pub fn cargo_verdict(
    log: &RunLog<'_>,
    entries: &[TestEntry],
    exit_code: Option<i32>,
    broken_when: &[String],
    cargo_home: Option<&OsStr>,
) -> Outcome {
    offline_cold_cache(read_verdict(log, entries, exit_code, broken_when), log, cargo_home)
}

/// `cargo_verdict`'s outcome before the offline rule: every step but the last.
fn read_verdict(log: &RunLog<'_>, entries: &[TestEntry], exit_code: Option<i32>, broken_when: &[String]) -> Outcome {
    let outcome = |verdict, reason: String| Outcome { verdict, reason, exit_code };
    if let Some(reason) = find_broken(log.plain_lines(), BROKEN_PHRASES, broken_when) {
        return outcome(Verdict::Broken, reason);
    }
    let Some(code) = exit_code else {
        return outcome(Verdict::Broken, "the run was killed by a signal".to_string());
    };
    let gap = unread_results(log);
    if let Some(reason) = gap.as_ref().filter(|_| a_summary_counts_a_failure(log)) {
        return outcome(Verdict::Broken, reason.clone());
    }
    let gap = gap.unwrap_or_default();
    if let Some(errors) = (code != 0).then(|| build_errors(log)).flatten() {
        let build = format!("the build failed: {}", errors.join("; "));
        return outcome(Verdict::Failed, if gap.is_empty() { build } else { format!("{build}; {gap}") });
    }
    if entries.iter().any(|entry| entry.outcome == TestOutcome::Failed) {
        return outcome(Verdict::Failed, gap);
    }
    let no_tests = ran_no_tests(log, entries);
    if code != 0 && !(no_tests && nextest_found_no_tests(log)) {
        return outcome(Verdict::Failed, gap);
    }
    outcome(if no_tests { Verdict::NoTests } else { Verdict::Proven }, gap)
}

/// Whether any libtest summary line in the log, colour stripped, counts a failed test.
fn a_summary_counts_a_failure(log: &RunLog<'_>) -> bool {
    log.plain_lines().any(|line| libtest_summary(&line).is_some_and(|(_, failed)| failed > 0))
}

/// nextest's line, at the start of a line, for a run whose guard (`--no-tests=fail`, its default) found nothing
/// to run, which it ends with a non-zero exit.
fn nextest_found_no_tests(log: &RunLog<'_>) -> bool {
    log.plain_lines().any(|line| line.starts_with("error: no tests to run"))
}
