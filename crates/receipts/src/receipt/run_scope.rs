use serde::{Deserialize, Serialize};

/// What kind of run made a receipt. A `Whole` or `Reach` run whose verdict is not `not available` is shared in the
/// directory when it is kept with the receipt's own kind (`shared_scope`): a `Whole` run of a reach receipt is shared
/// and kept as `Reach`, a `Reach` run of any other receipt stays in the store; `Failed`, `NoCheckFile` and `Reproduce`
/// runs stay in the store (spec s7 table, item 11; s14).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RunScope {
    #[serde(rename = "whole")]
    Whole,
    /// A `--failed` run.
    #[serde(rename = "failed")]
    Failed,
    /// A run with no check file.
    #[serde(rename = "no check file")]
    NoCheckFile,
    /// A `--reach` run, or a `Whole` run of a reach receipt, kept as `Reach`; shared in the directory like `Whole`
    /// when its receipt is a reach receipt.
    #[serde(rename = "reach")]
    Reach,
    /// A `ccjin reproduce` run of code that is not the folder's own; kept in the store only (spec s14).
    #[serde(rename = "reproduce")]
    Reproduce,
}
