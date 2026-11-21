//! One number a plain measure prints (spec s15).

/// A number a plain measure's run prints as `name=value unit`, one to a line. The measure fails when the printed
/// value is below `min` or above `max`; a number with neither has no limit.
#[derive(Debug, Clone, PartialEq)]
pub struct MeasureNumber {
    /// The name the run prints before `=`.
    pub name: String,
    /// The lowest value that passes, when the check sets one.
    pub min: Option<f64>,
    /// The highest value that passes, when the check sets one.
    pub max: Option<f64>,
}
