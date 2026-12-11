use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TimePart {
    pub started_ms: u64,
    pub wall_seconds: f64,
    pub cpu_seconds: f64,
    pub build_seconds: Option<f64>,
    pub load: Option<f64>,
    pub other_load: Option<f64>,
}
