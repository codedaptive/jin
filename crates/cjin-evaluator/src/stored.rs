//! The rows that are not code: a result keeps them as they were stored.
use cjin_rows::{Row, DECL, OUT, PROGRAM};

/// True for a row outside the code a test covers: a file or program outside the worktree, a tool's version, or a
/// Python environment. A new compiler, tool or package changes nothing, so such a row keeps its stored hash.
pub(super) fn kept(row: &Row) -> bool {
    row.kind == OUT
        || row.kind == PROGRAM
        || row.kind == DECL && (row.name.starts_with("version:") || row.name.starts_with("python:"))
}
