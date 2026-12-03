use std::collections::HashMap;

use super::test_name::test_name;
use crate::text::strip_colour;
use crate::{TestEntry, TestOutcome};

/// One entry per test from a vitest run's output, colour stripped first, in the order each name is first seen.
/// Two kinds of line are read. The verbose reporter's ` ✓ <file> > ... > <test> 3ms` (`×` failed, `↓` skipped,
/// `□` todo, which did not run), its mark after at most one space: the default reporter's per-file lines name no
/// test, and its per-test lines under a failed file are indented further and give only the test's own name, so
/// neither is read. A verbose `×` line's following `→ <message>` line is its message. And the default reporter's
/// `FAIL  <file> > ... > <test>` lines after its `Failed Tests` banner (a `Failed Suites` banner's lines are files
/// and suites, not tests, and a file's ` [ <file> ]` line names no test): the message is the first non-empty line
/// of the error printed under it, the place the error's first `❯ <file>:<line>:<col>` line, the error ending at the
/// next `⎯` divider or `FAIL` line. vitest prints several `FAIL` lines over one error they share. A name seen again
/// fills the place and message its entry left empty, and a failure is never hidden by an earlier line of the same
/// name. Each `it.each`/`test.each` row is named by its own title, so it is its own entry. The runner adds
/// `--reporter=verbose` to a run that starts vitest by name and names no reporter (`report_command`), so a check
/// written plainly is read from the verbose lines; a run through a package script (`npm test`) is read from the
/// default reporter's lines.
pub fn read_tests(output: &str) -> Vec<TestEntry> {
    let plain = strip_colour(output);
    let lines: Vec<&str> = plain.lines().collect();
    let mut entries: Vec<TestEntry> = Vec::new();
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut in_failed_tests = false;
    for (index, line) in lines.iter().enumerate() {
        if let Some(failed_tests) = banner(line) {
            in_failed_tests = failed_tests;
            continue;
        }
        let found = match fail_text(line) {
            Some(text) if in_failed_tests => failed_entry(text, &lines[index + 1..]),
            Some(_) => None,
            None => verbose_entry(line, lines.get(index + 1)),
        };
        let Some(found) = found else { continue };
        match seen.get(&found.name) {
            Some(&at) => merge(&mut entries[at], found),
            None => {
                seen.insert(found.name.clone(), entries.len());
                entries.push(found);
            }
        }
    }
    entries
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

/// A `Failed Tests` entry from its `FAIL` line's text and the lines after it.
fn failed_entry(text: &str, after: &[&str]) -> Option<TestEntry> {
    let mut entry = TestEntry::new(test_name(text)?, TestOutcome::Failed);
    let block: Vec<&str> = after
        .iter()
        .skip_while(|line| fail_text(line).is_some())
        .take_while(|line| fail_text(line).is_none() && !line.trim_start().starts_with('⎯'))
        .map(|line| line.trim())
        .collect();
    entry.message = block.iter().find(|line| !line.is_empty()).map(|line| line.to_string());
    entry.place = block.iter().find_map(|line| line.strip_prefix("❯ ")).map(str::to_string);
    Some(entry)
}

/// A verbose reporter's line for one test, with the message of a failure from the line after it. A test that passed
/// with vitest's retry mark (` (retry x2)`) failed before it passed, so it is flaky; vitest prints nothing of the
/// failed tries, so it has no place or message. One that failed with the mark failed every try and is not flaky.
fn verbose_entry(line: &str, next: Option<&&str>) -> Option<TestEntry> {
    let line = line.strip_prefix(' ').unwrap_or(line);
    let mut chars = line.chars();
    let outcome = match chars.next()? {
        '✓' => TestOutcome::Passed,
        '×' => TestOutcome::Failed,
        '↓' | '□' => TestOutcome::Skipped,
        _ => return None,
    };
    let name = test_name(chars.as_str().strip_prefix(' ')?)?;
    let (name, retried) = without_suffixes(&name, outcome);
    let mut entry = TestEntry { flaky: retried && outcome == TestOutcome::Passed, ..TestEntry::new(name, outcome) };
    if outcome == TestOutcome::Failed {
        entry.message = next.and_then(|line| line.trim().strip_prefix("→ ")).map(str::to_string);
    }
    Some(entry)
}

/// `name` without the suffixes vitest prints after a test's name, in its order: ` <n>ms` (on a test that ran),
/// ` (retry x<n>)`, ` (repeat x<n>)`, ` <n> MB heap used`, ` [<note>]` (on a skipped test), and whether the retry
/// mark was one of them. A skipped test has no duration, so a skipped test named `waits 5ms` keeps its name.
fn without_suffixes(name: &str, outcome: TestOutcome) -> (String, bool) {
    let mut name = name;
    if outcome == TestOutcome::Skipped && name.ends_with(']') {
        name = name.rsplit_once(" [").map_or(name, |(head, _)| head);
    }
    name = cut(name, " ", " MB heap used");
    name = cut(name, " (repeat x", ")");
    let before_retry = name.len();
    name = cut(name, " (retry x", ")");
    let retried = name.len() < before_retry;
    if outcome != TestOutcome::Skipped {
        name = cut(name, " ", "ms");
    }
    (name.to_string(), retried)
}

/// `text` without a trailing `<before><digits><after>`; `text` itself when it has none.
fn cut<'a>(text: &'a str, before: &str, after: &str) -> &'a str {
    text.strip_suffix(after)
        .and_then(|rest| rest.rsplit_once(before))
        .filter(|(_, digits)| !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit()))
        .map_or(text, |(head, _)| head)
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
