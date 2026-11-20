use super::read_tests;
use crate::text::strip_colour;
use crate::TestOutcome;

/// True when no line of `output`, colour stripped, shows that a test ran. A test ran when a libtest
/// `test result:` line counts more than 0 passed or failed, a nextest `Summary [...] N tests run:` line has N above
/// 0, or a per-test line passed or failed. Lines that count files or binaries (`Running unittests src/lib.rs`,
/// `Starting 3 tests across 2 binaries`) are not evidence: they say what was found, not what ran. Ignored and
/// skipped tests did not run, so a run of only those ran nothing. The rule asks whether any part ran, so one
/// empty part (a binary with `running 0 tests`) never outweighs another part that ran.
pub fn ran_no_tests(output: &str) -> bool {
    let plain = strip_colour(output);
    let summary_ran = plain.lines().any(|line| libtest_summary_ran(line) || nextest_summary_ran(line));
    !summary_ran && read_tests(&plain).iter().all(|entry| entry.outcome == TestOutcome::Skipped)
}

/// `test result: ok. 3 passed; 0 failed; 1 ignored; ...` with a passed or failed count above 0.
fn libtest_summary_ran(line: &str) -> bool {
    let Some(counts) = line.trim().strip_prefix("test result:") else { return false };
    let words: Vec<&str> = counts.split_whitespace().collect();
    words.windows(2).any(|pair| {
        let label = pair[1].trim_end_matches([';', ',', '.']);
        (label == "passed" || label == "failed") && pair[0].parse::<u64>().is_ok_and(|count| count > 0)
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
