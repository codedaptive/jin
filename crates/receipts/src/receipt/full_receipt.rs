use serde::{Deserialize, Serialize};

use super::{Number, Receipt, ReproducesPart};

/// The receipt with the parts added after milestone 1, kept beside `Receipt` so callers that build a `Receipt`
/// keep compiling. The receipt's keys sit at the top level beside the added ones. With no numbers, no reproduces
/// and no replaces its text is exactly the `Receipt`'s, so receipts written before keep their ids. Later parts
/// are added here the same way: optional, and left out of the text when empty.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FullReceipt {
    #[serde(flatten)]
    pub receipt: Receipt,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub numbers: Vec<Number>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reproduces: Option<ReproducesPart>,
    /// The ids of the receipts this run replaced when it settled a dispute (spec s7, s9); empty for any other run.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub replaces: Vec<String>,
}
