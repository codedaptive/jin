//! Places a value's problem in its file: byte offset to line and column.

use crate::line_index::LineIndex;
use crate::value_error::ValueError;
use crate::Problem;

/// The `Problem` for `e`, found in the check file `file` whose text `lines` indexes.
pub(crate) fn to_problem(file: &str, lines: &LineIndex<'_>, e: ValueError) -> Problem {
    let (line, col) = lines.line_col(e.at);
    Problem { file: file.to_string(), line, col, what: e.what, fix: e.fix }
}

#[cfg(test)]
#[path = "to_problem_tests.rs"]
mod to_problem_tests;
