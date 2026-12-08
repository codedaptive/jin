use serde::de::Error;
use serde::{Deserialize, Deserializer};
use serde_json::Value;

use super::full_receipt_text::FullReceiptText;
use super::FullReceipt;

/// Reads what `Serialize for FullReceipt` writes: `skipped_names` taken out of `tests` (empty when absent; a value
/// that is not an array of strings is an error), `not_counted` read from it (false when absent; a value that is not
/// a bool is an error), then the rest as `FullReceiptText`. `not_counted` stays in `tests`, where the receipt's
/// reader checks the counts against it (`Deserialize for Receipt`).
impl<'de> Deserialize<'de> for FullReceipt {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut value = Value::deserialize(deserializer)?;
        let tests = value.get_mut("tests").and_then(Value::as_object_mut);
        let (names, not_counted) = match tests {
            Some(tests) => (tests.remove("skipped_names"), tests.get("not_counted").cloned()),
            None => (None, None),
        };
        let skipped_tests = match names {
            Some(names) => serde_json::from_value(names).map_err(D::Error::custom)?,
            None => Vec::new(),
        };
        let not_counted = match not_counted {
            Some(flag) => serde_json::from_value(flag).map_err(D::Error::custom)?,
            None => false,
        };
        let text: FullReceiptText = serde_json::from_value(value).map_err(D::Error::custom)?;
        Ok(FullReceipt {
            receipt: text.receipt,
            numbers: text.numbers,
            reproduces: text.reproduces,
            replaces: text.replaces,
            settles: text.settles,
            skipped_tests,
            not_counted,
        })
    }
}
