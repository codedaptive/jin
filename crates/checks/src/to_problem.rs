//! Places a value's problem in its file: byte offset to line and column.

use crate::line_col::line_col;
use crate::value_error::ValueError;
use crate::Problem;

/// The `Problem` for `e`, found in the check file `file` whose whole text is `text`.
pub(crate) fn to_problem(file: &str, text: &str, e: ValueError) -> Problem {
    let (line, col) = line_col(text, e.at);
    Problem { file: file.to_string(), line, col, what: e.what, fix: e.fix }
}

#[cfg(test)]
#[path = "to_problem_tests.rs"]
mod to_problem_tests;
