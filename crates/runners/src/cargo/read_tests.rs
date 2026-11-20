use std::collections::HashMap;

use super::binary_header::binary_header;
use super::failure_details::failure_details;
use crate::text::strip_colour;
use crate::{TestEntry, TestOutcome};

/// One entry per test from `cargo test` or `cargo nextest` output, colour stripped first, in the order each test
/// is first seen. A test is its binary and its name, so two binaries' tests of one name are two entries; a later
/// line for the same test replaces its outcome, so a nextest retry that passes leaves the test passed. libtest's
/// `test <name> ... ok | FAILED | ignored[, reason]` lines are read (bench lines and the `test result:` summary
/// are not entries), each in the binary of the section it is in (`binary_header`). So are nextest's status lines
/// `PASS [   0.004s] <binary-id> <name>`, whose binary is the id and whose name is the last word, the test's path
/// as libtest prints it. A failed entry carries the place and message of the first panic the output gives for
/// its name in its binary.
pub fn read_tests(output: &str) -> Vec<TestEntry> {
    let plain = strip_colour(output);
    let mut entries: Vec<TestEntry> = Vec::new();
    let mut binaries: Vec<String> = Vec::new();
    let mut seen: HashMap<(String, String), usize> = HashMap::new();
    let mut section = String::new();
    for line in plain.lines() {
        if let Some(header) = binary_header(line) {
            section = header;
            continue;
        }
        let read = libtest_line(line)
            .map(|(name, outcome)| (section.as_str(), name, outcome))
            .or_else(|| nextest_line(line));
        let Some((binary, name, outcome)) = read else { continue };
        let key = (binary.to_string(), name.to_string());
        match seen.get(&key) {
            Some(&index) => entries[index].outcome = outcome,
            None => {
                seen.insert(key, entries.len());
                binaries.push(binary.to_string());
                entries.push(TestEntry::new(name, outcome));
            }
        }
    }
    add_failure_details(&mut entries, &binaries, &plain);
    entries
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

/// A libtest per-test line: `test tests::adds ... ok`.
fn libtest_line(line: &str) -> Option<(&str, TestOutcome)> {
    let (name, status) = line.trim().strip_prefix("test ")?.split_once(" ... ")?;
    let outcome = match status.trim() {
        "ok" => TestOutcome::Passed,
        "FAILED" => TestOutcome::Failed,
        status if status.starts_with("ignored") => TestOutcome::Skipped,
        _ => return None,
    };
    Some((name.trim(), outcome))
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
