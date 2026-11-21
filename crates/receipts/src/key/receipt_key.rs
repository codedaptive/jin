use serde::{Deserialize, Serialize};

/// The key: made only of what is in the repository, so every machine works out the same key for the same code.
/// The platform and tool versions are recorded in the receipt, never here.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ReceiptKey {
    /// The covered-code hash, lowercase hex.
    pub code: String,
    /// The check's definition hash, lowercase hex.
    pub definition: String,
}
