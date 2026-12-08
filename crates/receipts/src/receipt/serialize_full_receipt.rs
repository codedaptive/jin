use serde::ser::Error;
use serde::{Serialize, Serializer};
use serde_json::Value;

use super::full_receipt_text::FullReceiptText;
use super::FullReceipt;

/// Writes the receipt's keys at the top level beside numbers, reproduces, replaces and settles
/// (`FullReceiptText`), and inside `tests` the skipped names as `skipped_names`, left out when there are none, and
/// `"not_counted": true`, left out when false. Tests that are not counted have no `passed`, `failed` or `skipped`
/// (spec s7): their counts are not a count of the tests.
impl Serialize for FullReceipt {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let text = FullReceiptText {
            receipt: self.receipt.clone(),
            numbers: self.numbers.clone(),
            reproduces: self.reproduces.clone(),
            replaces: self.replaces.clone(),
            settles: self.settles.clone(),
        };
        let mut value = serde_json::to_value(text).map_err(S::Error::custom)?;
        // `tests` is always an object: it is the receipt's `TestsPart`.
        if let Some(tests) = value.get_mut("tests").and_then(Value::as_object_mut) {
            if !self.skipped_tests.is_empty() {
                tests.insert("skipped_names".to_owned(), Value::from(self.skipped_tests.clone()));
            }
            if self.not_counted {
                tests.insert("not_counted".to_owned(), Value::Bool(true));
                for count in ["passed", "failed", "skipped"] {
                    tests.remove(count);
                }
            }
        }
        value.serialize(serializer)
    }
}
