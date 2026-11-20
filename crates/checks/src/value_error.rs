//! A problem found while reading one value, before its byte offset is turned into a line and column.

/// A problem at a byte offset in a check file's text; `to_problem` makes it a `Problem`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ValueError {
    /// Byte offset in the file's whole text that the problem points at.
    pub(crate) at: usize,
    /// What is wrong.
    pub(crate) what: String,
    /// How to fix it.
    pub(crate) fix: String,
}
