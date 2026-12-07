use serde_json::Value;

use crate::receipt::{seal_receipt, Receipt};

/// `receipt` sealed and read back as the JSON a reach receipt carries for its base, for the lookup's tests.
pub(in crate::lookup) fn fixture_base(receipt: Receipt) -> Value {
    serde_json::from_str(&seal_receipt(receipt).text).expect("a sealed receipt's text is JSON")
}
