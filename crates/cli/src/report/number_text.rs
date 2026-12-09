//! number_text: one named number as plain text.
use receipts::Number;

/// The number as `name=value unit`, or `name=value` when its unit is empty; the value in Rust's shortest form for
/// an `f64` (`100`, `1.5`).
pub fn number_text(n: &Number) -> String {
    match n.unit.as_str() {
        "" => format!("{}={}", n.name, n.value),
        unit => format!("{}={} {unit}", n.name, n.value),
    }
}
