use std::collections::HashMap;

use super::binary_header::binary_header;
use super::failure_details::failure_details;
use super::libtest_line::libtest_line;
use super::libtest_summary::libtest_summary;
use crate::text::strip_colour;
use crate::{TestEntry, TestOutcome};

/// One entry per test from `cargo test` or `cargo nextest` output, colour stripped first, in the order each test
/// is first seen. A test is its binary and its name, so two binaries' tests of one name are two entries; a later
/// line for the same test replaces its outcome. A pass after a failure is the tool's retry passing (nextest's
/// `TRY 1 FAIL` then `TRY 2 PASS`), so the entry is Passed and flaky, as is a test nextest's `FLAKY 2/3` line names;
/// a later failure makes it Failed and not flaky. libtest's
/// per-test results are read with `libtest_line` (bench lines and the `test result:` summary are not entries),
/// each in the binary of the section it is in (`binary_header`): `test <name> ... ok | FAILED | ignored[, reason]`,
/// and, when tests run one at a time, a result a test's child process pushed down by writing onto its
/// `test <name> ... ` line, whose status comes alone on a later line and is paired with that name. A section
/// header or a summary line ends a test waiting for its status. In a section whose libtest summaries count 0 failed
/// in total, a result `libtest_line` reads as failed is not libtest's (its counts say no test failed), so it gives
/// no entry and leaves an existing entry as it is; a section with no summary keeps its failed results. A nextest
/// retry block (`--- TRY 1 STDOUT: ... ---`) holds one try's own output, which that try's status line reports, so
/// its libtest lines give no entry, change none and are not counted in its section's summaries. nextest's status
/// lines `PASS [   0.004s] <binary-id> <name>` are read too, their binary the id and their name the last word, the
/// test's path as libtest prints it. A failed or flaky entry carries the place and message of the first panic the
/// output gives for its name in its binary, for a flaky entry its first failed try's.
pub fn read_tests(output: &str) -> Vec<TestEntry> {
    let plain = strip_colour(output);
    let mut entries: Vec<TestEntry> = Vec::new();
    let mut binaries: Vec<String> = Vec::new();
    let mut seen: HashMap<(String, String), usize> = HashMap::new();
    let mut section = String::new();
    let mut in_try = false;
    let mut pending: Option<String> = None;
    let summary_failed = summary_failed(&plain);
    for line in plain.lines() {
        if let Some(header) = binary_header(line) {
            section = header;
            in_try = try_block(line);
            pending = None;
            continue;
        }
        if libtest_summary(line).is_some() {
            pending = None;
            continue;
        }
        let libtest = if in_try { None } else { libtest_line(line, &mut pending) };
        let read = match libtest {
            Some((_, TestOutcome::Failed)) if summary_failed.get(&section) == Some(&0) => continue,
            Some((name, outcome)) => Some((section.clone(), name, outcome, false)),
            None => nextest_line(line),
        };
        let Some((binary, name, outcome, flaky)) = read else { continue };
        let key = (binary, name);
        match seen.get(&key) {
            Some(&index) => record(&mut entries[index], outcome, flaky),
            None => {
                entries.push(TestEntry { flaky, ..TestEntry::new(key.1.as_str(), outcome) });
                binaries.push(key.0.clone());
                seen.insert(key, entries.len() - 1);
            }
        }
    }
    add_failure_details(&mut entries, &binaries, &plain);
    entries
}

/// Gives `entry` the outcome a later line read for its test, `flaky` when that line is nextest's `FLAKY`. A pass
/// after a failure, or after a flaky pass, is flaky; any other outcome is not.
fn record(entry: &mut TestEntry, outcome: TestOutcome, flaky: bool) {
    entry.flaky = outcome == TestOutcome::Passed && (flaky || entry.flaky || entry.outcome == TestOutcome::Failed);
    entry.outcome = outcome;
}

/// Whether a header line opens a nextest retry block, `--- TRY <n> STDOUT: ... ---` or its `STDERR` form.
fn try_block(header: &str) -> bool {
    header.trim_start().starts_with("--- TRY ")
}

/// The failed counts of each section's libtest summaries, summed, by the section's name (`""` for the lines before
/// any header); a section with no summary has no count, and a summary in a nextest retry block is not counted.
fn summary_failed(plain: &str) -> HashMap<String, u64> {
    let mut section = String::new();
    let mut in_try = false;
    let mut failed: HashMap<String, u64> = HashMap::new();
    for line in plain.lines() {
        if let Some(header) = binary_header(line) {
            section = header;
            in_try = try_block(line);
        } else if let Some((_, count)) = libtest_summary(line).filter(|_| !in_try) {
            *failed.entry(section.clone()).or_default() += count;
        }
    }
    failed
}

/// Gives each failed or flaky entry the place and message of the first panic for its name in its binary,
/// `binaries[i]` being entry i's; a flaky entry's first panic is its first failed try's.
fn add_failure_details(entries: &mut [TestEntry], binaries: &[String], plain: &str) {
    let details = failure_details(plain);
    let failed =
        entries.iter_mut().zip(binaries).filter(|(entry, _)| entry.outcome == TestOutcome::Failed || entry.flaky);
    for (entry, binary) in failed {
        if let Some((_, _, place, message)) = details.iter().find(|(b, n, _, _)| b == binary && *n == entry.name) {
            entry.place = Some(place.clone());
            entry.message = Some(message.clone());
        }
    }
}

/// A nextest status line, as (binary id, test path, outcome, flaky): the status word, alone, after `TRY n`, or as
/// `FLAKY n/m`, a pass that is flaky; the time in brackets; then the binary id and the test's path. `START`,
/// `SLOW`, `RETRY` and other words are progress, not an outcome.
fn nextest_line(line: &str) -> Option<(String, String, TestOutcome, bool)> {
    let line = line.trim();
    let (word, rest) = line.split_once(' ')?;
    let (status, rest) = match word {
        "TRY" => after_word(rest)?.trim_start().split_once(' ')?,
        "FLAKY" => ("PASS", after_word(rest)?),
        _ => (word, rest),
    };
    let outcome = nextest_outcome(status)?;
    let after_time = rest.trim_start().strip_prefix('[')?.split_once(']')?.1;
    let mut words = after_time.split_whitespace().rev();
    let name = words.next()?;
    Some((words.next().unwrap_or("").to_string(), name.to_string(), outcome, word == "FLAKY"))
}

/// `text` after its first word: for `TRY 2 FAIL ...` given `2 FAIL ...`, `FAIL ...`; for `FLAKY 2/3 [...] ...`
/// given `2/3 [...] ...`, `[...] ...`.
fn after_word(text: &str) -> Option<&str> {
    text.trim_start().split_once(' ').map(|(_, rest)| rest)
}

/// The outcome a nextest status word stands for. `LEAK` is a test that passed and left a subprocess behind; a
/// test killed by any signal (`SIGSEGV`, `SIGABRT`, `SIGKILL`, ...) failed.
fn nextest_outcome(status: &str) -> Option<TestOutcome> {
    match status {
        "PASS" | "LEAK" => Some(TestOutcome::Passed),
        "FAIL" | "TIMEOUT" | "LEAK-FAIL" | "ABORT" => Some(TestOutcome::Failed),
        status if status.starts_with("SIG") => Some(TestOutcome::Failed),
        "SKIP" => Some(TestOutcome::Skipped),
        _ => None,
    }
}
