//! `testing_entries`: Swift Testing's part of a `swift test` run.
//!
//! No sibling unit tests: `read_tests_tests.rs` reads every shape it handles, plain and `--verbose`, real and
//! Linux's, through `read_tests`.

use super::is_place::is_place;
use super::testing_name::testing_name;
use crate::{TestEntry, TestOutcome};

/// One issue Swift Testing recorded: the test, the arguments of the row it was in (`None` outside a row), and
/// where and why.
struct Issue<'a> {
    name: String,
    args: Option<&'a str>,
    place: &'a str,
    message: &'a str,
}

/// One entry per Swift Testing test that ended (`passed after`, `failed after`, `skipped`), from colour-stripped
/// `swift test` output, in the order they ended; a failed one carries the place and message of the first
/// `recorded an issue at <place>: <message>` line for it. Each argument row of a parameterized test is its own
/// entry (spec s10) and its function gets none: `Test case passing N argument(s) <args> to <fn> started.` names
/// the row `<fn> [<args>]`, the arguments as printed (`--verbose` adds their types: `n → 2 (Swift.Int)`). A row
/// ends with its own `Test case passing ... passed|failed after` line, which only `--verbose` prints; otherwise
/// it ends with its function (`Test <fn> with N test cases passed|failed after`), failed when an issue line
/// `Test <fn> recorded an issue with N argument(s) <args> at ...` names its arguments and passed when none does.
/// A row whose function never ended gets no entry.
pub fn testing_entries(plain: &str) -> Vec<TestEntry> {
    let issues: Vec<Issue<'_>> = plain.lines().filter_map(issue_line).collect();
    let mut row_functions: Vec<String> = Vec::new();
    let mut open_rows: Vec<(String, &str)> = Vec::new();
    let mut entries = Vec::new();
    for line in plain.lines() {
        if let Some((function, args, rest)) = row_line(line) {
            match ended(rest) {
                Some(outcome) => {
                    open_rows.retain(|(f, a)| !(*f == function && *a == args));
                    let issue = row_issue(&issues, &function, args);
                    entries.push(entry(format!("{function} [{args}]"), outcome, issue));
                }
                None => open_rows.push((function.clone(), args)),
            }
            if !row_functions.contains(&function) {
                row_functions.push(function);
            }
        } else if let Some((name, outcome)) = testing_name(line).and_then(|(name, rest)| Some((name, ended(rest)?)))
        {
            if row_functions.contains(&name) {
                entries.extend(close_rows(&mut open_rows, &name, &issues));
            } else {
                let issue = issues.iter().find(|issue| issue.name == name && issue.args.is_none());
                entries.push(entry(name, outcome, issue));
            }
        }
    }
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

/// An entry, with the issue's place and message when it failed.
fn entry(name: String, outcome: TestOutcome, issue: Option<&Issue<'_>>) -> TestEntry {
    let mut entry = TestEntry::new(name, outcome);
    if let Some(issue) = issue.filter(|_| outcome == TestOutcome::Failed) {
        entry.place = Some(issue.place.to_string());
        entry.message = Some(issue.message.to_string());
    }
    entry
}

/// The entries of `function`'s rows still open when it ended: failed when an issue names their arguments.
fn close_rows(open_rows: &mut Vec<(String, &str)>, function: &str, issues: &[Issue<'_>]) -> Vec<TestEntry> {
    let (closing, left): (Vec<_>, Vec<_>) = std::mem::take(open_rows).into_iter().partition(|(f, _)| f == function);
    *open_rows = left;
    let close = |(_, args): (String, &str)| {
        let issue = row_issue(issues, function, args);
        let outcome = if issue.is_some() { TestOutcome::Failed } else { TestOutcome::Passed };
        entry(format!("{function} [{args}]"), outcome, issue)
    };
    closing.into_iter().map(close).collect()
}

/// The first issue recorded in `function`'s row with `args`. An issue line prints the arguments without the
/// type `--verbose` adds after each in a row's line, so the issue's arguments are the row's, or the row's less one
/// closing ` (<type>)`: a one-argument row's `n → 3 (Swift.Int)` is the issue's `n → 3`. A `--verbose` row of
/// several arguments, with a type after each, finds no issue, so its failed entry has no place.
fn row_issue<'i, 'a>(issues: &'i [Issue<'a>], function: &str, args: &str) -> Option<&'i Issue<'a>> {
    let typed = |rest: &str| rest.is_empty() || (rest.starts_with(" (") && rest.ends_with(')'));
    let same = |issue_args: &str| args.strip_prefix(issue_args).is_some_and(typed);
    issues.iter().find(|issue| issue.name == function && issue.args.is_some_and(same))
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

/// `Test <name> recorded an issue [with N argument(s) <args>] at <file:line:col>: <message>`. The arguments end
/// at the last ` at ` that a place and `: ` follow: an argument may hold ` at `, and a message rarely holds a
/// place.
fn issue_line(line: &str) -> Option<Issue<'_>> {
    let (name, rest) = testing_name(line)?;
    let recorded = rest.strip_prefix("recorded an issue ")?;
    let (args, located) = match recorded.strip_prefix("at ") {
        Some(located) => (None, located),
        None => {
            let listed = after_count(recorded.strip_prefix("with ")?)?;
            let splits = listed.match_indices(" at ").map(|(i, _)| (&listed[..i], &listed[i + " at ".len()..]));
            let (args, located) =
                splits.filter(|(_, located)| located.split_once(": ").is_some_and(|(place, _)| is_place(place))).last()?;
            (Some(args), located)
        }
    };
    let (place, message) = located.split_once(": ")?;
    Some(Issue { name, args, place, message })
}

/// The text after `N argument(s) `.
fn after_count(text: &str) -> Option<&str> {
    let counted = text.split_once(' ')?.1;
    counted.strip_prefix("arguments ").or_else(|| counted.strip_prefix("argument "))
}
