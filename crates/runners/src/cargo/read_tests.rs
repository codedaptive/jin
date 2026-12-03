use std::collections::HashMap;

use super::binary_header::binary_header;
use super::failure_details::failure_details;
use super::libtest_line::libtest_line;
use super::libtest_summary::libtest_summary;
use crate::text::strip_colour;
use crate::{TestEntry, TestOutcome};

/// One entry per test from `cargo test` or `cargo nextest` output, colour stripped first, in the order each test
/// is first seen. A test is its binary and its name, so two binaries' tests of one name are two entries; a later
/// line for the same test replaces its outcome, so a nextest retry that passes leaves the test passed. libtest's
/// per-test results are read with `libtest_line` (bench lines and the `test result:` summary are not entries),
/// each in the binary of the section it is in (`binary_header`): `test <name> ... ok | FAILED | ignored[, reason]`,
/// and, when tests run one at a time, a result a test's child process pushed down by writing onto its
/// `test <name> ... ` line, whose status comes alone on a later line and is paired with that name. A section
/// header or a summary line ends a test waiting for its status. In a section whose libtest summaries count 0 failed
/// in total, a result `libtest_line` reads as failed is not libtest's (its counts say no test failed), so it gives
/// no entry and leaves an existing entry as it is; a section with no summary keeps its failed results. nextest's
/// status lines
/// `PASS [   0.004s] <binary-id> <name>` are read too, their binary the id and their name the last word, the test's
/// path as libtest prints it. A failed entry carries the place and message of the first panic the output gives for
/// its name in its binary.
pub fn read_tests(output: &str) -> Vec<TestEntry> {
    let plain = strip_colour(output);
    let mut entries: Vec<TestEntry> = Vec::new();
    let mut binaries: Vec<String> = Vec::new();
    let mut seen: HashMap<(String, String), usize> = HashMap::new();
    let mut section = String::new();
    let mut pending: Option<String> = None;
    let summary_failed = summary_failed(&plain);
    for line in plain.lines() {
        if let Some(header) = binary_header(line) {
            section = header;
            pending = None;
            continue;
        }
        if libtest_summary(line).is_some() {
            pending = None;
            continue;
        }
        let read = match libtest_line(line, &mut pending) {
            Some((_, TestOutcome::Failed)) if summary_failed.get(&section) == Some(&0) => continue,
            Some((name, outcome)) => Some((section.clone(), name, outcome)),
            None => nextest_line(line).map(|(binary, name, outcome)| (binary.to_string(), name.to_string(), outcome)),
        };
        let Some((binary, name, outcome)) = read else { continue };
        let key = (binary, name);
        match seen.get(&key) {
            Some(&index) => entries[index].outcome = outcome,
            None => {
                entries.push(TestEntry::new(key.1.as_str(), outcome));
                binaries.push(key.0.clone());
                seen.insert(key, entries.len() - 1);
            }
        }
    }
    add_failure_details(&mut entries, &binaries, &plain);
    entries
}

/// The failed counts of each section's libtest summaries, summed, by the section's name (`""` for the lines before
/// any header); a section with no summary has no count.
fn summary_failed(plain: &str) -> HashMap<String, u64> {
    let mut section = String::new();
    let mut failed: HashMap<String, u64> = HashMap::new();
    for line in plain.lines() {
        if let Some(header) = binary_header(line) {
            section = header;
        } else if let Some((_, count)) = libtest_summary(line) {
            *failed.entry(section.clone()).or_default() += count;
        }
    }
    failed
}

/// Gives each failed entry the place and message of the first panic for its name in its binary, `binaries[i]`
/// being entry i's.
fn add_failure_details(entries: &mut [TestEntry], binaries: &[String], plain: &str) {
    let details = failure_details(plain);
    let failed = entries.iter_mut().zip(binaries).filter(|(entry, _)| entry.outcome == TestOutcome::Failed);
    for (entry, binary) in failed {
        if let Some((_, _, place, message)) = details.iter().find(|(b, n, _, _)| b == binary && *n == entry.name) {
            entry.place = Some(place.clone());
            entry.message = Some(message.clone());
        }
    }
}

/// A nextest status line, as (binary id, test path, outcome): the status word (after `TRY n` or as `FLAKY n/m`),
/// the time in brackets, then the binary id and the test's path. `START`, `SLOW`, `RETRY` and other words are
/// progress, not an outcome.
fn nextest_line(line: &str) -> Option<(&str, &str, TestOutcome)> {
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
    Some((words.next().unwrap_or(""), name, outcome))
}

/// `text` after its first word: the attempt number of `TRY 2 FAIL`, the count of `FLAKY 2/3`.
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
