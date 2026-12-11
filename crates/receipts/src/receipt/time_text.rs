use serde::{Deserialize, Serialize};

use super::present::present;

#[derive(Serialize, Deserialize)]
pub(super) struct TimeText {
    pub(super) started_ms: u64,
    #[serde(default, deserialize_with = "present")]
    pub(super) wall_seconds: Option<Option<f64>>,
    #[serde(default, deserialize_with = "present")]
    pub(super) cpu_seconds: Option<Option<f64>>,
    #[serde(default, deserialize_with = "present")]
    pub(super) build_seconds: Option<Option<f64>>,
    pub(super) load: Option<f64>,
    #[serde(default)]
    pub(super) other_load: Option<f64>,
}
