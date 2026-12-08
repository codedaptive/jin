//! `issue_line`: the issue one Swift Testing line records.
//!
//! No sibling unit tests: `read_tests_tests.rs` reads every issue shape it handles through `read_tests`.

use super::after_count::after_count;
use super::is_place::is_place;
use super::issue::Issue;
use super::testing_name::testing_name;

/// `Test <name> recorded an issue [with N argument(s) <args>] at <file:line:col>: <message>`. The arguments end
/// at the last ` at ` that a place and `: ` follow: an argument may hold ` at `, and a message rarely holds a
/// place.
pub(super) fn issue_line(line: &str) -> Option<Issue<'_>> {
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
