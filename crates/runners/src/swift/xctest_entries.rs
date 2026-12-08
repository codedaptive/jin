//! `xctest_entries`: XCTest's part of a `swift test` run.
//!
//! No sibling unit tests: `read_tests_tests.rs` reads every shape it handles, Darwin's on real output and
//! Linux's, through `read_tests`.

use std::collections::HashMap;

use crate::text::RunLog;
use crate::{TestEntry, TestOutcome};

/// One entry per XCTest test that ended, from a `swift test` run's log read line by line without colour, in output
/// order. An ended test is a `Test Case '<test>' passed|failed|skipped (...)` line: `<test>` is `-[Mod.Class test]`
/// on Darwin and `Class.test` on Linux, and the entry is named `Mod.Class/test` or `Class/test`, the form `swift
/// test --filter` takes. `started` lines make no entry. A failed entry carries the place (`<path>:<line>`) and
/// message of the first `<path>:<line>: error: <test> : <message>` line for its test, before or after its
/// `Test Case` line, found in a second pass over the log when a test failed. A `--parallel` run's `[i/n] Testing
/// Mod.Class/test` progress lines make no entry, since they are printed for skipped tests too; such a run prints
/// `Test Case` lines only for the tests that failed, so its passing and skipped XCTests give no entries.
pub fn xctest_entries(log: &RunLog<'_>) -> Vec<TestEntry> {
    let mut entries = Vec::new();
    // Each failed test, as printed, and the entries that wait for its failure line.
    let mut failed: HashMap<String, Vec<usize>> = HashMap::new();
    for line in log.plain_lines() {
        let Some((test, outcome)) = test_case_line(&line) else { continue };
        if outcome == TestOutcome::Failed {
            failed.entry(test.to_string()).or_default().push(entries.len());
        }
        entries.push(TestEntry::new(filter_name(test), outcome));
    }
    let mut lines = log.plain_lines();
    while !failed.is_empty() {
        let Some(line) = lines.next() else { break };
        let Some((place, after)) = line.trim().split_once(": error: ") else { continue };
        // The test is all of `after` before one of its ` : ` (any, overlapping ones too); a test's first line wins,
        // so it stops waiting.
        let tests_end = after.char_indices().map(|(at, _)| at).filter(|&at| after[at..].starts_with(" : "));
        for at in tests_end {
            for index in failed.remove(&after[..at]).unwrap_or_default() {
                entries[index].place = Some(place.to_string());
                entries[index].message = Some(after[at + " : ".len()..].to_string());
            }
        }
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
