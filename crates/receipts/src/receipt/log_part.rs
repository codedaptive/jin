use serde::{Deserialize, Serialize};

/// The log's length and hash; the log itself stays in the store of the machine that ran it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LogPart {
    /// Length in characters.
    pub chars: u64,
    pub hash: String,
}
