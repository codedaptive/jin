//! RunsCall: what one `ccjin run` call puts in its runs.jsonl line.
//! No sibling test: it only declares a plain struct, which has no behaviour a test could fail on.

use super::RunsCheck;

/// What one `ccjin run` call puts in its runs.jsonl line besides time, folder and session (spec s16).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RunsCall {
    /// The repository's top folder; None when no store was opened (nothing selected, or an error before the run).
    pub top: Option<String>,
    /// The call's checks, in report order.
    pub checks: Vec<RunsCheck>,
}
