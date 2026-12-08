use serde::ser::{Serialize, SerializeMap, Serializer};
use serde_json::{Map, Value};

/// A JSON value's compact text with its top-level `id` and `signature` left out, keys sorted: the text a receipt's
/// id is the hash of. The signature is made after the id (`seal_receipt_built`), so it cannot be part of it. The
/// text is written from the value as it is; no copy of the value is made.
pub(crate) fn value_text_without_id(value: &Value) -> String {
    match value.as_object() {
        // Writing a JSON map of string keys and Values to a String cannot fail.
        Some(object) => serde_json::to_string(&WithoutId(object)).unwrap_or_default(),
        None => value.to_string(),
    }
}

/// A borrowed object that serializes as itself minus its `id` and `signature` entries, in the map's (sorted) order.
struct WithoutId<'a>(&'a Map<String, Value>);

impl Serialize for WithoutId<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(None)?;
        for (key, value) in self.0.iter().filter(|(key, _)| !matches!(key.as_str(), "id" | "signature")) {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
