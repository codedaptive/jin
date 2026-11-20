//! What reading the check files gives: the checks that are sound and every problem found.

use crate::{Check, Problem};

/// The result of reading every check file given.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Checked {
    /// The checks with no problem, in the order the files were given, then by position in the file.
    pub checks: Vec<Check>,
    /// Every problem found, sorted by file, line and column.
    pub problems: Vec<Problem>,
}
