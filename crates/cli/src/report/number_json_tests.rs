use super::number_json;
use crate::json::json_text;
use receipts::Number;

#[test]
fn number_json_writes_name_value_and_unit() {
    let rows = [
        ("speed", 100.0, "ops", r#"{"name":"speed","value":100,"unit":"ops"}"#),
        ("size", 2.0, "", r#"{"name":"size","value":2,"unit":""}"#),
        ("ratio", 1.5, "x", r#"{"name":"ratio","value":1.5,"unit":"x"}"#),
    ];
    for (name, value, unit, expected) in rows {
        let n = Number { name: name.to_string(), value, unit: unit.to_string() };
        assert_eq!(json_text(&number_json(&n)), expected, "{name}");
    }
}
