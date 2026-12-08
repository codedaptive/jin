use serde::Deserialize;
use serde_json::Value;

/// The ids a receipt's text names in its `replaces` (spec s7), read from the value `checked_receipt_value` has
/// already parsed: empty when the member is absent or the value is not an object holding a list of strings there.
/// Callers pass a value whose name check has passed, so a bad member reads as empty only for a text written by hand;
/// that can only leave a pair to dispute, never hide one. A text that repeats `replaces` never reaches it: the checked
/// read refuses a repeated key.
pub(crate) fn replaces_of(value: &Value) -> Vec<String> {
    value.get("replaces").and_then(|replaces| Vec::<String>::deserialize(replaces).ok()).unwrap_or_default()
}
