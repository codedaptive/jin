use serde_json::Value;

use super::{id_of_text, value_text_without_id};

/// Whether a receipt's JSON carries the id of its own text: its top-level `id` is a string equal to the hash of the
/// text without `id` and `signature`. For a receipt no read has checked, such as a reach receipt's carried base.
pub(crate) fn id_matches_text(value: &Value) -> bool {
    value.get("id").and_then(Value::as_str) == Some(id_of_text(&value_text_without_id(value)).as_str())
}
