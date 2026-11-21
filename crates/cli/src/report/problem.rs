//! Problem: one problem found in a file, with the fix to make.

/// One problem at a place in a file (a check file's error, for one), with what is wrong and how to fix it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Problem {
    pub file: String,
    pub line: u32,
    pub col: u32,
    /// What is wrong.
    pub what: String,
    /// What to do about it.
    pub fix: String,
}
