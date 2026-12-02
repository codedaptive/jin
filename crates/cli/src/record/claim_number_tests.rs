use receipts::Number;

use super::claim_number;

fn number(name: &str, value: f64, unit: &str) -> Number {
    Number { name: name.into(), value, unit: unit.into() }
}

#[test]
fn claim_number_takes_its_own_unit_else_the_printed_one_else_none() {
    let printed = [number("latency", 3.0, "ms"), number("speed", 50.0, "ops")];
    // A row: its name, the claim's unit, the printed numbers, and the number expected.
    let rows: [(&str, Option<&str>, &[Number], Number); 3] = [
        ("no unit written: the printed number's unit", None, &printed, number("speed", 52.0, "ops")),
        ("a unit written: its own, whatever was printed", Some("km"), &printed, number("speed", 52.0, "km")),
        ("no unit written and nothing printed: no unit", None, &[], number("speed", 52.0, "")),
    ];
    for (name, unit, printed, expected) in rows {
        assert_eq!(claim_number("speed", 52.0, unit, printed), expected, "{name}");
    }
}
