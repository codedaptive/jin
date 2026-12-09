//! GitattributesLine: what `ccjin init` did about the receipts line in the top .gitattributes.
//! No sibling test: it only declares a type. with_receipts_line_tests, init_json_tests, init_plain_tests and
//! init_changed_tests cover its use.

/// What `ccjin init` did about the line `validation/jin/** -diff merge=binary` in the top .gitattributes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GitattributesLine {
    /// It added the line as the last line, making the file when it was missing.
    Added,
    /// It put the line in place of the first line equal to `validation/jin/** -diff`.
    Replaced,
    /// A line equal to it was there already: nothing written.
    There,
}
