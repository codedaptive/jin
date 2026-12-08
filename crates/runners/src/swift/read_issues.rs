//! `read_issues`: the issues Swift Testing recorded for the entries that wait for one.
//!
//! No sibling unit tests: `read_tests_tests.rs` reads failed tests and rows, plain and `--verbose`, through
//! `read_tests`.

use std::collections::HashMap;

use super::issue_line::issue_line;
use super::issue_wants::IssueWants;
use crate::text::RunLog;
use crate::{TestEntry, TestOutcome};

/// Gives each entry in `wants` the first issue recorded for it, wherever in the log: it is failed, with the issue's
/// place and message. Read in one pass line by line without colour, which stops once no entry waits.
pub(super) fn read_issues(log: &RunLog<'_>, mut wants: IssueWants, entries: &mut [TestEntry]) {
    let mut lines = log.plain_lines();
    while !(wants.tests.is_empty() && wants.rows.is_empty()) {
        let Some(line) = lines.next() else { return };
        let Some(issue) = issue_line(&line) else { continue };
        let found = match issue.args {
            None => wants.tests.remove(&issue.name).unwrap_or_default(),
            Some(args) => row_wants(&mut wants.rows, &issue.name, args),
        };
        for at in found {
            entries[at].outcome = TestOutcome::Failed;
            entries[at].place = Some(issue.place.to_string());
            entries[at].message = Some(issue.message.to_string());
        }
    }
}

/// The entries of `function`'s waiting rows an issue with `issue_args` is recorded in, which stop waiting. An issue
/// line prints the arguments without the type `--verbose` adds after each in a row's line, so the issue's arguments
/// are the row's, or the row's less one closing ` (<type>)`: a one-argument row's `n → 3 (Swift.Int)` is the issue's
/// `n → 3`. A `--verbose` row of several arguments, with a type after each, finds no issue, so its failed entry has
/// no place.
fn row_wants(rows: &mut HashMap<String, Vec<(usize, String)>>, function: &str, issue_args: &str) -> Vec<usize> {
    let Some(waiting) = rows.get_mut(function) else { return Vec::new() };
    let typed = |rest: &str| rest.is_empty() || (rest.starts_with(" (") && rest.ends_with(')'));
    let (found, left): (Vec<_>, Vec<_>) =
        std::mem::take(waiting).into_iter().partition(|(_, args)| args.strip_prefix(issue_args).is_some_and(typed));
    let none_left = left.is_empty();
    *waiting = left;
    if none_left {
        rows.remove(function);
    }
    found.into_iter().map(|(at, _)| at).collect()
}
