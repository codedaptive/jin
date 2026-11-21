//! `xctest_entries`: XCTest's part of a `swift test` run.
//!
//! No sibling unit tests: `read_tests_tests.rs` reads every shape it handles, Darwin's on real output and
//! Linux's, through `read_tests`.

use crate::{TestEntry, TestOutcome};

/// One entry per XCTest test that ended, from colour-stripped `swift test` output, in output order. An ended test
/// is a `Test Case '<test>' passed|failed|skipped (...)` line: `<test>` is `-[Mod.Class test]` on Darwin and
/// `Class.test` on Linux, and the entry is named `Mod.Class/test` or `Class/test`, the form `swift test --filter`
/// takes. `started` lines make no entry. A failed entry carries the place (`<path>:<line>`) and message of the
/// first `<path>:<line>: error: <test> : <message>` line for its test. A `--parallel` run's `[i/n] Testing
/// Mod.Class/test` progress lines make no entry, since they are printed for skipped tests too; such a run prints
/// `Test Case` lines only for the tests that failed, so its passing and skipped XCTests give no entries.
pub fn xctest_entries(plain: &str) -> Vec<TestEntry> {
    let mut entries = Vec::new();
    for line in plain.lines() {
        let Some((test, outcome)) = test_case_line(line) else { continue };
        let mut entry = TestEntry::new(filter_name(test), outcome);
        if outcome == TestOutcome::Failed {
            if let Some((place, message)) = plain.lines().find_map(|line| failure_line(line, test)) {
                entry.place = Some(place.to_string());
                entry.message = Some(message.to_string());
            }
        }
        entries.push(entry);
    }
    entries
}

/// `Test Case '<test>' passed (0.001 seconds).` as the test as printed and how it ended.
fn test_case_line(line: &str) -> Option<(&str, TestOutcome)> {
    let (test, verb) = line.trim().strip_prefix("Test Case '")?.split_once("' ")?;
    let outcome = match verb.split_whitespace().next()? {
        "passed" => TestOutcome::Passed,
        "failed" => TestOutcome::Failed,
        "skipped" => TestOutcome::Skipped,
        _ => return None,
    };
    Some((test, outcome))
}

/// `-[Mod.Class test]` as `Mod.Class/test`, `Class.test` as `Class/test`.
fn filter_name(test: &str) -> String {
    let split = match test.strip_prefix("-[").and_then(|inner| inner.strip_suffix(']')) {
        Some(inner) => inner.split_once(' '),
        None => test.rsplit_once('.'),
    };
    split.map_or_else(|| test.to_string(), |(class, method)| format!("{class}/{method}"))
}

/// `<path>:<line>: error: <test> : <message>` for `test`, as its place and message.
fn failure_line<'a>(line: &'a str, test: &str) -> Option<(&'a str, &'a str)> {
    let (place, after) = line.trim().split_once(": error: ")?;
    Some((place, after.strip_prefix(test)?.strip_prefix(" : ")?))
}
