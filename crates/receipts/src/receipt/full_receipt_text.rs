use serde::{Deserialize, Serialize};

use super::{Number, Receipt, ReproducesPart};

/// The full receipt's JSON text without the skipped names: the receipt's keys at the top level beside the added
/// ones, each added part left out when empty and read back empty when absent. `FullReceipt` goes through it in
/// both directions and puts `skipped_names` inside `tests` itself.
#[derive(Serialize, Deserialize)]
pub(super) struct FullReceiptText {
    #[serde(flatten)]
    pub(super) receipt: Receipt,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(super) numbers: Vec<Number>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) reproduces: Option<ReproducesPart>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(super) replaces: Vec<String>,
}
