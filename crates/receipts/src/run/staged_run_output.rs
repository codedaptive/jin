use serde_json::Value;

use crate::receipt::{RunScope, SealedReceipt};
use crate::store::StagedLog;

/// What a staged run hands back for publishing: the sealed receipt, its test names (already scrubbed), the kind of
/// run, the staged log and the full results. `staged` is the copy `Store::stage_log_path` made; the receipt is sealed
/// from `staged.log`, so it names the log `Store::publish_staged` keeps.
#[derive(Debug)]
pub struct StagedRunOutput {
    pub sealed: SealedReceipt,
    pub test_names: Vec<String>,
    pub scope: RunScope,
    pub staged: StagedLog,
    pub results: Value,
}
