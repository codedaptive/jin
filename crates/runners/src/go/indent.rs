//! `indent`: how far a line of go's output is indented.
//!
//! No sibling unit tests: proved through `plain_entries` by `plain_entries_tests.rs`, whose failures' details are
//! found by it.

/// Leading whitespace of a line, in bytes; an empty line counts none, so it ends a block of deeper lines.
pub(super) fn indent(line: &str) -> usize {
    line.len() - line.trim_start().len()
}
