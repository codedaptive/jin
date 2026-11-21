use serde::{Deserialize, Serialize};

use crate::key::ReceiptKey;

/// The mark of one attempt, written to `.tensile/marks/` when a run starts and cleared when it finishes (spec
/// s7, "A run that never finished"): which check, which key, and the process running it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StartMark {
    pub check: String,
    pub key: ReceiptKey,
    pub pid: u32,
    pub started_ms: u64,
}
