//! claim_number: a claim given to `ccjin reproduce` as the number it compares.
use receipts::Number;

/// The claim `name=value` as a `Number` (S-95): its unit is `unit` when the claim wrote one, else the unit of the
/// number named `name` in `printed`, else `""`. A claim with no unit thus agrees on the unit the run printed, and
/// compares on its value alone.
pub fn claim_number(name: &str, value: f64, unit: Option<&str>, printed: &[Number]) -> Number {
    let unit = unit
        .or_else(|| printed.iter().find(|number| number.name == name).map(|number| number.unit.as_str()))
        .unwrap_or_default();
    Number { name: name.to_string(), value, unit: unit.to_string() }
}
