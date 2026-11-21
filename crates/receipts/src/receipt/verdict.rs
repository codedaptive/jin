use serde::{Deserialize, Serialize};

/// A run's verdict (spec s9), written by its JSON name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Verdict {
    #[serde(rename = "proven")]
    Proven,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "no tests")]
    NoTests,
    #[serde(rename = "hung")]
    Hung,
    #[serde(rename = "broken")]
    Broken,
    #[serde(rename = "not available")]
    NotAvailable,
}
