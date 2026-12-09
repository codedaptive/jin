use serde::{Deserialize, Serialize};

/// A run's verdict (spec s9), written by its JSON name.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Verdict {
    #[serde(rename = "proven")]
    Proven,
    #[serde(rename = "failed")]
    Failed,
    /// Every test passed in the end, but at least one failed first and passed when run once more alone in the
    /// same run (spec s9, s11).
    #[serde(rename = "flaky")]
    Flaky,
    #[serde(rename = "no tests")]
    NoTests,
    #[serde(rename = "hung")]
    Hung,
    /// The default: a receipt built from defaults says nothing about the code, so it never answers (spec s8) and
    /// never passes for a proof.
    #[default]
    #[serde(rename = "broken")]
    Broken,
    #[serde(rename = "not available")]
    NotAvailable,
}
