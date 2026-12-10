use crate::text::RunLog;
use crate::{TestEntry, TestOutcome};

/// The statuses of a `Tests` summary whose tests did not run.
const NOT_RUN: &[&str] = &["skipped", "todo"];

/// True when nothing in a vitest run's log, read line by line without colour, shows that a test ran. A test ran when
/// one of the run's `entries` (`read_tests`, from its verbose and `Failed Tests` lines) passed or failed, or a
/// `Tests` summary line (`Tests  1 failed | 9 passed | 3 skipped (13)`) counts above 0 any status but `skipped`
/// and `todo`, so `expected fail` counts as ran. A `Test Files` summary
/// never shows a test ran: it counts files, whose tests may all be skipped. A count outside a whole `Tests` line
/// (`5 passed` printed by a test itself) is not read, since it is the code's output, not vitest's: unlike
/// codeteam-jj's `lane_ran_no_tests`, a stray count never turns no tests into a pass. The rule asks whether any
/// part ran, so one empty part (a second vitest run printing `No test files found`, or `Tests  no tests`) never
/// outweighs a part that ran.
pub fn ran_no_tests(log: &RunLog<'_>, entries: &[TestEntry]) -> bool {
    let summary_ran = log.plain_lines().any(|line| tests_summary_ran(&line));
    !summary_ran && entries.iter().all(|entry| entry.outcome == TestOutcome::Skipped)
}

/// A whole `Tests` summary line, `<n> <words>` items joined by ` | ` then ` (<total>)`, with a count above 0 of a
/// status that ran.
fn tests_summary_ran(line: &str) -> bool {
    let Some(rest) = line.trim().strip_prefix("Tests") else { return false };
    if !rest.starts_with(char::is_whitespace) {
        return false;
    }
    let Some((items, total)) = rest.trim_start().rsplit_once(" (") else { return false };
    let Some(total) = total.strip_suffix(')') else { return false };
    if total.parse::<u64>().is_err() {
        return false;
    }
    let counts: Option<Vec<(u64, &str)>> = items.split(" | ").map(count).collect();
    counts.is_some_and(|counts| counts.iter().any(|&(n, status)| n > 0 && !NOT_RUN.contains(&status)))
}

/// One `<n> <words>` item: its count and its status words.
fn count(item: &str) -> Option<(u64, &str)> {
    let (n, words) = item.split_once(' ')?;
    let words_ok = !words.is_empty() && words.split(' ').all(|word| word.chars().all(|c| c.is_ascii_alphabetic()));
    if !words_ok {
        return None;
    }
    Some((n.parse().ok()?, words))
}
