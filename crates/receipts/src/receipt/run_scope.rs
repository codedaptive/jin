use serde::{Deserialize, Serialize};

/// What kind of run made a receipt. Only a `Whole` run whose verdict is not `not available` is shared in the
/// directory; `Failed`, `NoCheckFile` and `Reproduce` runs stay in the store (spec s7 table, item 11; s14).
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
    /// A `tn reproduce` run of code that is not the folder's own; kept in the store only (spec s14).
    #[serde(rename = "reproduce")]
    Reproduce,
}
