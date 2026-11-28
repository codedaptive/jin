use serde::{Deserialize, Serialize};

/// When the run started and what it cost.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TimePart {
    /// Milliseconds since the Unix epoch; the latest start on a platform governs.
    pub started_ms: u64,
    /// Set to 0.0 by sealing or reading when the receipt's `durations` say the wall time is not measured.
    pub wall_seconds: f64,
    /// CPU seconds of the whole process tree. Set to 0.0 by sealing or reading when the receipt's `durations` say the
    /// CPU time is not measured.
    pub cpu_seconds: f64,
    /// Build seconds apart from test seconds, where the runner can tell.
    pub build_seconds: Option<f64>,
    /// The machine's load at the start.
    pub load: Option<f64>,
}
