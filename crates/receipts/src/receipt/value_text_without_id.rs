use serde_json::Value;

/// A JSON value's compact text with its top-level `id` left out, keys sorted: the text a receipt's id is the
/// hash of.
pub(super) fn value_text_without_id(value: &Value) -> String {
    let mut without_id = value.clone();
    if let Some(object) = without_id.as_object_mut() {
        object.remove("id");
    }
    without_id.to_string()
}
