//! A problem in a check file, with where it is and how to fix it.

/// One problem, printed as `file:line:col  what  fix`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    /// The check file's repository-relative path.
    pub file: String,
    /// The line, counted from 1.
    pub line: usize,
    /// The column, counted from 1 in characters (not bytes).
    pub col: usize,
    /// What is wrong.
    pub what: String,
    /// How to fix it.
    pub fix: String,
}
