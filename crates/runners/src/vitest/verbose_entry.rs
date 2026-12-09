//! `verbose_entry`: the test one verbose reporter line names.
//!
//! No sibling unit tests: `read_tests_tests.rs` reads every line shape it handles through `read_tests`.

use super::test_name::test_name;
use crate::{TestEntry, TestOutcome};

/// A verbose reporter's line for one test, without a message: a failure's is on the line after it, which its reader
/// adds. A test that passed with vitest's retry mark (` (retry x2)`) failed before it passed, so it is flaky;
/// vitest prints nothing of the failed tries, so it has no place or message. One that failed with the mark failed
/// every try and is not flaky.
pub(super) fn verbose_entry(line: &str) -> Option<TestEntry> {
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
    Some(TestEntry { flaky: retried && outcome == TestOutcome::Passed, ..TestEntry::new(name, outcome) })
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
