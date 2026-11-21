use super::claim_agrees;
use crate::receipt::Number;

fn number(name: &str, value: f64, unit: &str) -> Number {
    Number { name: name.into(), value, unit: unit.into() }
}

#[test]
fn it_compares_the_claim_with_the_number_of_its_name() {
    let printed = [number("count", 3.0, ""), number("latency", 10.5, "ms")];
    let rows = [
        ("present and agrees: 0.5 / 10", number("latency", 10.0, "ms"), true),
        ("present, past tolerance: 2.5 / 8", number("latency", 8.0, "ms"), false),
        ("present, other unit", number("latency", 10.5, "s"), false),
        ("absent", number("throughput", 10.5, "ms"), false),
    ];
    for (case, claim, agrees) in rows {
        assert_eq!(claim_agrees(&claim, &printed, 0.1), agrees, "{case}");
    }
}
