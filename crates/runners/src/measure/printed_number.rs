//! `PrintedNumber`: one named number a measure's run printed (spec s15).

/// One number a plain measure's run printed as `name=value unit`: its name, its value and its unit.
#[derive(Debug, Clone, PartialEq)]
pub struct PrintedNumber {
    /// The name printed before `=`.
    pub name: String,
    /// The value printed after `=`, a finite number.
    pub value: f64,
    /// The text printed after the value, trimmed; empty when the run printed none.
    pub unit: String,
}
