//! number_json: one named number as a JSON object.
use crate::json::{member, JsonValue};
use receipts::Number;

/// The number as `{name, value, unit}`: the value a JSON number, the unit a string, empty when it has none.
pub fn number_json(n: &Number) -> JsonValue {
    JsonValue::Obj(vec![
        member("name", JsonValue::Str(n.name.clone())),
        member("value", JsonValue::Num(n.value)),
        member("unit", JsonValue::Str(n.unit.clone())),
    ])
}
