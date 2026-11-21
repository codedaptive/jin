use serde_json::Value;

use crate::receipt::{RunScope, SealedReceipt};

/// What a run hands back for publishing: the sealed receipt, its test names (already scrubbed), the kind of run,
/// the log and the full results.
#[derive(Clone, Debug, PartialEq)]
pub struct RunOutput {
    pub sealed: SealedReceipt,
    pub test_names: Vec<String>,
    pub scope: RunScope,
    pub log: Vec<u8>,
    pub results: Value,
}
