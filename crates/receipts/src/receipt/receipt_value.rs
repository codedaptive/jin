use serde_json::Value;

use super::Receipt;

/// The receipt as a JSON value; its objects keep their keys sorted.
///
/// Turning a `Receipt` into a `Value` cannot fail: every map in it has string keys, and every impl is derived except
/// `Receipt`'s own, which writes through the derived `ReceiptMirror` (a non-finite float becomes `null`). So there is no error to return, and the `Null` fallback is never taken.
pub(super) fn receipt_value(receipt: &Receipt) -> Value {
    serde_json::to_value(receipt).unwrap_or(Value::Null)
}
