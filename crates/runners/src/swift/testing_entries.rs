//! `testing_entries`: Swift Testing's part of a `swift test` run.
//!
//! No sibling unit tests: `read_tests_tests.rs` reads every shape it handles, plain and `--verbose`, real and
//! Linux's, through `read_tests`.

use super::after_count::after_count;
use super::issue_wants::IssueWants;
use super::read_issues::read_issues;
use super::testing_name::testing_name;
use crate::text::RunLog;
use crate::{TestEntry, TestOutcome};

/// One entry per Swift Testing test that ended (`passed after`, `failed after`, `skipped`), from a `swift test`
/// run's log read line by line without colour, in the order they ended; a failed one carries the place and message
/// of the first `recorded an issue at <place>: <message>` line for it, found in a second pass (`read_issues`) when
/// an entry waits for one. Each argument row of a parameterized test is its own
/// entry (spec s10) and its function gets none: `Test case passing N argument(s) <args> to <fn> started.` names
/// the row `<fn> [<args>]`, the arguments as printed (`--verbose` adds their types: `n → 2 (Swift.Int)`). A row
/// ends with its own `Test case passing ... passed|failed after` line, which only `--verbose` prints; otherwise
/// it ends with its function (`Test <fn> with N test cases passed|failed after`), failed when an issue line
/// `Test <fn> recorded an issue with N argument(s) <args> at ...` names its arguments and passed when none does.
/// A row whose function never ended gets no entry.
pub fn testing_entries(log: &RunLog<'_>) -> Vec<TestEntry> {
    let mut row_functions: Vec<String> = Vec::new();
    let mut open_rows: Vec<(String, String)> = Vec::new();
    let mut entries = Vec::new();
    let mut wants = IssueWants::default();
    for line in log.plain_lines() {
        if let Some((function, args, rest)) = row_line(&line) {
            if !row_functions.contains(&function) {
                row_functions.push(function.clone());
            }
            let Some(outcome) = ended(rest) else {
                open_rows.push((function, args.to_string()));
                continue;
            };
            open_rows.retain(|(f, a)| !(*f == function && a == args));
            if outcome == TestOutcome::Failed {
                wants.rows.entry(function.clone()).or_default().push((entries.len(), args.to_string()));
            }
            entries.push(TestEntry::new(format!("{function} [{args}]"), outcome));
            continue;
        }
        let Some((name, outcome)) = testing_name(&line).and_then(|(name, rest)| Some((name, ended(rest)?))) else {
            continue;
        };
        if row_functions.contains(&name) {
            close_rows(&mut open_rows, &name, &mut entries, &mut wants);
            continue;
        }
        if outcome == TestOutcome::Failed {
            wants.tests.entry(name.clone()).or_default().push(entries.len());
        }
        entries.push(TestEntry::new(name, outcome));
    }
    read_issues(log, wants, &mut entries);
    entries
}

/// How a test or row ended, from the text after its name; None for `started.` and issue lines.
fn ended(rest: &str) -> Option<TestOutcome> {
    match rest.split_whitespace().next()? {
        "passed" => Some(TestOutcome::Passed),
        "failed" => Some(TestOutcome::Failed),
        word if word.starts_with("skipped") => Some(TestOutcome::Skipped),
        _ => None,
    }
}

/// The entries of `function`'s rows still open when it ended: passed, each waiting in `wants` for an issue that names
/// its arguments, which makes it failed.
fn close_rows(
    open_rows: &mut Vec<(String, String)>,
    function: &str,
    entries: &mut Vec<TestEntry>,
    wants: &mut IssueWants,
) {
    let (closing, left): (Vec<_>, Vec<_>) = std::mem::take(open_rows).into_iter().partition(|(f, _)| f == function);
    *open_rows = left;
    for (_, args) in closing {
        wants.rows.entry(function.to_string()).or_default().push((entries.len(), args.clone()));
        entries.push(TestEntry::new(format!("{function} [{args}]"), TestOutcome::Passed));
    }
}

/// `Test case passing N argument(s) <args> to <fn> <verb>` as the function's name (read as `testing_name` reads a
/// test's), the arguments, and the text from the verb. The arguments end at the line's last ` to `.
fn row_line(line: &str) -> Option<(String, &str, &str)> {
    let (glyph, after) = line.split_once("Test case passing ")?;
    let (args, tail) = after_count(after)?.rsplit_once(" to ")?;
    let read = format!("{glyph}Test {tail}");
    let (function, rest) = testing_name(&read)?;
    // `rest` ends the line read, which ends with `tail`, so it is `tail`'s suffix of the same length.
    let rest_len = rest.len();
    Some((function, args, &tail[tail.len() - rest_len..]))
}
