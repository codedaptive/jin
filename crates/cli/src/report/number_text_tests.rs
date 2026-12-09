use super::number_text;
use receipts::Number;

#[test]
fn number_text_writes_name_value_and_unit() {
    let rows = [
        ("speed", 100.0, "ops", "speed=100 ops"),
        ("size", 2.0, "", "size=2"),
        ("ratio", 1.5, "x", "ratio=1.5 x"),
    ];
    for (name, value, unit, expected) in rows {
        let n = Number { name: name.to_string(), value, unit: unit.to_string() };
        assert_eq!(number_text(&n), expected, "{name}");
    }
}
