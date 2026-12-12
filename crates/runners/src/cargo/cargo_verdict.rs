use std::ffi::OsStr;

use receipts::{Outcome, Verdict};

use super::libtest_section::LibtestSection;
use super::offline_cold_cache::offline_cold_cache;
use super::unread_results::unread_results;
use super::{build_errors, ran_no_tests, BROKEN_PHRASES};
use crate::broken::find_broken;
use crate::text::RunLog;
use crate::{TestEntry, TestOutcome};

pub fn cargo_verdict(
    log: &RunLog<'_>,
    entries: &[TestEntry],
    exit_code: Option<i32>,
    broken_when: &[String],
    cargo_home: Option<&OsStr>,
) -> Outcome {
    offline_cold_cache(read_verdict(log, entries, exit_code, broken_when), log, cargo_home)
}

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

fn a_summary_counts_a_failure(log: &RunLog<'_>) -> bool {
    LibtestSection::binary_counts(log).values().any(|&(_, failed)| failed > 0)
}

/// nextest's line, at the start of a line, for a run whose guard (`--no-tests=fail`, its default) found nothing
/// to run, which it ends with a non-zero exit.
fn nextest_found_no_tests(log: &RunLog<'_>) -> bool {
    log.plain_lines().any(|line| line.starts_with("error: no tests to run"))
}
