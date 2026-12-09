use std::collections::HashMap;

use super::failed_block::FailedBlock;
use super::test_name::test_name;
use super::verbose_entry::verbose_entry;
use crate::text::RunLog;
use crate::{TestEntry, TestOutcome};

/// One entry per test from a vitest run's log, read in one pass line by line without colour, in the order each name
/// is first seen. Two kinds of line are read. The verbose reporter's ` ✓ <file> > ... > <test> 3ms` (`×` failed, `↓`
/// skipped, `□` todo, which did not run), its mark after at most one space: the default reporter's per-file lines
/// name no test, and its per-test lines under a failed file are indented further and give only the test's own name,
/// so neither is read. A verbose `×` line's following `→ <message>` line is its message. And the default reporter's
/// `FAIL  <file> > ... > <test>` lines after its `Failed Tests` banner (a `Failed Suites` banner's lines are files
/// and suites, not tests, and a file's ` [ <file> ]` line names no test): the message is the first non-empty line of
/// the error printed under it, the place the error's first `❯ <file>:<line>:<col>` line, the error ending at the
/// next `⎯` divider or `FAIL` line. vitest prints several `FAIL` lines over one error they share. A name seen again
/// fills the place and message its entry left empty, and a failure is never hidden by an earlier line of the same
/// name. Each `it.each`/`test.each` row is named by its own title, so it is its own entry. The runner adds
/// `--reporter=verbose` to a run that starts vitest by name and names no reporter (`report_command`), so a check
/// written plainly is read from the verbose lines; a run through a package script (`npm test`) is read from the
/// default reporter's lines.
pub fn read_tests(log: &RunLog<'_>) -> Vec<TestEntry> {
    let mut entries: Vec<TestEntry> = Vec::new();
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut in_failed_tests = false;
    let mut block = FailedBlock::default();
    // A verbose line's failed test, read before the line after it, which may hold its message.
    let mut awaiting: Option<TestEntry> = None;
    for line in log.plain_lines() {
        let fail = fail_text(&line);
        if fail.is_none() {
            block.read(&line, &mut entries);
        }
        if let Some(mut found) = awaiting.take() {
            found.message = line.trim().strip_prefix("→ ").map(str::to_string);
            add(&mut entries, &mut seen, found);
        }
        match (banner(&line), fail) {
            (Some(failed_tests), _) => in_failed_tests = failed_tests,
            (None, Some(text)) if in_failed_tests => fail_line(text, &mut block, &mut entries, &mut seen),
            (None, Some(_)) => {}
            (None, None) => awaiting = verbose_line(&line, &mut entries, &mut seen),
        }
    }
    if let Some(found) = awaiting {
        add(&mut entries, &mut seen, found);
    }
    entries
}

/// Reads a `Failed Tests` section's `FAIL` line, its `text` after `FAIL`: a failed entry, under the error `block`
/// it shares with the `FAIL` lines just before it, or a new error when the line before it is not one.
fn fail_line(text: &str, block: &mut FailedBlock, entries: &mut Vec<TestEntry>, seen: &mut HashMap<String, usize>) {
    if !block.joining {
        *block = FailedBlock { joining: true, ..FailedBlock::default() };
    }
    if let Some(name) = test_name(text) {
        block.tests.push(add(entries, seen, TestEntry::new(name, TestOutcome::Failed)));
    }
}

/// Reads a line that may be a verbose reporter's line for one test: adds its entry, or gives back a failed one, whose
/// message is on the next line.
fn verbose_line(line: &str, entries: &mut Vec<TestEntry>, seen: &mut HashMap<String, usize>) -> Option<TestEntry> {
    let found = verbose_entry(line)?;
    if found.outcome == TestOutcome::Failed {
        return Some(found);
    }
    add(entries, seen, found);
    None
}

/// For a `⎯⎯ <title> ⎯⎯` banner, whether it opens the `Failed Tests` section; None for any other line, the
/// `⎯⎯[1/9]⎯` dividers included.
fn banner(line: &str) -> Option<bool> {
    let line = line.trim();
    (line.starts_with('⎯') && line.chars().any(char::is_alphabetic)).then(|| line.contains("Failed Tests"))
}

/// The text after `FAIL` on a `FAIL` line.
fn fail_text(line: &str) -> Option<&str> {
    line.trim_start().strip_prefix("FAIL ")
}

/// Adds `found` to `entries` as a new entry, or folds it into the entry of the same name; the entry's index.
fn add(entries: &mut Vec<TestEntry>, seen: &mut HashMap<String, usize>, found: TestEntry) -> usize {
    if let Some(&at) = seen.get(&found.name) {
        merge(&mut entries[at], found);
        return at;
    }
    seen.insert(found.name.clone(), entries.len());
    entries.push(found);
    entries.len() - 1
}

/// Folds a later line for the same test into its entry: a failure makes it failed and not flaky.
fn merge(entry: &mut TestEntry, found: TestEntry) {
    if found.outcome == TestOutcome::Failed {
        entry.outcome = TestOutcome::Failed;
        entry.flaky = false;
    }
    entry.place = entry.place.take().or(found.place);
    entry.message = entry.message.take().or(found.message);
}
