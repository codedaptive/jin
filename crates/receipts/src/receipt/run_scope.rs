use serde::{Deserialize, Serialize};

/// What kind of run made a receipt. A `Whole` or `Reach` run whose verdict is not `not available` is shared in the
/// directory when it is kept with the receipt's own kind (`shared_scope`): a `Whole` run of a reach receipt is shared
/// and kept as `Reach`, a `Reach` run of any other receipt stays in the store; a receipt that carries `only` names is
/// kept as `Only` whatever run made it; `Failed`, `NoCheckFile`, `Reproduce` and `Only` runs stay in the store (spec s7
/// table, item 11; s13; s14).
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
    /// An `--only` run, or any run of a receipt that carries `only` names: kept in the store only and never counted
    /// (spec s7 store table, s13).
    #[serde(rename = "only")]
    Only,
}
