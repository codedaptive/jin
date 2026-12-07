//! member: one member of a JSON object, as `JsonValue::Obj` holds it.
use super::JsonValue;

/// One object member: `key` as owned text, then `value`.
pub(crate) fn member(key: &str, value: JsonValue) -> (String, JsonValue) {
    (key.to_owned(), value)
}
