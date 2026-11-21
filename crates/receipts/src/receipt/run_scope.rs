use serde::{Deserialize, Serialize};

/// What kind of run made a receipt. Only a `Whole` run whose verdict is not `not available` is shared in the
/// directory; the others stay in the store (spec s7 table, item 11).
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
}
