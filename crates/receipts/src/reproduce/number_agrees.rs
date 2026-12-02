use crate::receipt::Number;

/// Whether `second` reproduces `first` (spec s14, orchestrate's rule): the same unit, and `|a - b|` divided by
/// the larger of `|a|` and 1 at most `tolerance`, where `a` is the first value. The divisor never drops below 1
/// so a first value near zero does not make every difference look huge. Names are not compared: the caller
/// pairs the numbers by name.
pub fn number_agrees(first: &Number, second: &Number, tolerance: f64) -> bool {
    first.unit == second.unit
        && (first.value - second.value).abs() / first.value.abs().max(1.0) <= tolerance
}
