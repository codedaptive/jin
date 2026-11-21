use super::number_agrees;
use crate::receipt::Number;

fn number(value: f64, unit: &str) -> Number {
    Number { name: "n".into(), value, unit: unit.into() }
}

#[test]
fn it_agrees_within_the_tolerance_of_the_first_value_or_one() {
    let rows = [
        ("equal", 10.0, "ms", 10.0, "ms", 0.1, true),
        ("exactly at the limit: 1 / 10", 10.0, "ms", 11.0, "ms", 0.1, true),
        ("past the limit: 1.5 / 10", 10.0, "ms", 11.5, "ms", 0.1, false),
        ("the first value divides, not the second: 1.05 / 10", 10.0, "ms", 11.05, "ms", 0.1, false),
        ("small first value divides by 1: 0.05", 0.2, "ms", 0.25, "ms", 0.1, true),
        ("zero first value divides by 1: 0.2", 0.0, "ms", 0.2, "ms", 0.1, false),
        ("negative first value: 4 / 50", -50.0, "ms", -54.0, "ms", 0.1, true),
        ("units differ", 10.0, "ms", 10.0, "s", 0.1, false),
    ];
    for (case, a, a_unit, b, b_unit, tolerance, agrees) in rows {
        assert_eq!(number_agrees(&number(a, a_unit), &number(b, b_unit), tolerance), agrees, "{case}");
    }
}
