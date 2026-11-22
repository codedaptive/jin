use serde::de::Error;
use serde::{Deserialize, Deserializer};
use serde_json::Value;

use super::full_receipt_text::FullReceiptText;
use super::FullReceipt;

/// Reads what `Serialize for FullReceipt` writes: `skipped_names` taken out of `tests` (empty when absent; a value
/// that is not an array of strings is an error), then the rest as `FullReceiptText`.
impl<'de> Deserialize<'de> for FullReceipt {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut value = Value::deserialize(deserializer)?;
        let tests = value.get_mut("tests").and_then(Value::as_object_mut);
        let names = tests.and_then(|tests| tests.remove("skipped_names"));
        let skipped_tests = match names {
            Some(names) => serde_json::from_value(names).map_err(D::Error::custom)?,
            None => Vec::new(),
        };
        let text: FullReceiptText = serde_json::from_value(value).map_err(D::Error::custom)?;
        Ok(FullReceipt {
            receipt: text.receipt,
            numbers: text.numbers,
            reproduces: text.reproduces,
            replaces: text.replaces,
            skipped_tests,
        })
    }
}
