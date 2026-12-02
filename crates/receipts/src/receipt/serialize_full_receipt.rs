use serde::ser::Error;
use serde::{Serialize, Serializer};
use serde_json::Value;

use super::full_receipt_text::FullReceiptText;
use super::FullReceipt;

/// Writes the receipt's keys at the top level beside numbers, reproduces and replaces (`FullReceiptText`), and the
/// skipped names as `skipped_names` inside `tests`, left out when there are none.
impl Serialize for FullReceipt {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let text = FullReceiptText {
            receipt: self.receipt.clone(),
            numbers: self.numbers.clone(),
            reproduces: self.reproduces.clone(),
            replaces: self.replaces.clone(),
        };
        let mut value = serde_json::to_value(text).map_err(S::Error::custom)?;
        // `tests` is always an object: it is the receipt's `TestsPart`.
        let tests = value.get_mut("tests").and_then(Value::as_object_mut);
        if let Some(tests) = tests.filter(|_| !self.skipped_tests.is_empty()) {
            tests.insert("skipped_names".to_owned(), Value::from(self.skipped_tests.clone()));
        }
        value.serialize(serializer)
    }
}
