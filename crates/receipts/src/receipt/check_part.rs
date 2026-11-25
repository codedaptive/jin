use serde::{Deserialize, Serialize};

/// The check as run: enough to repeat the run from the receipt alone.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CheckPart {
    pub id: String,
    /// The grade of the evidence (spec s9).
    pub kind: String,
    pub level: Option<String>,
    /// The check as run: its fields as read from the check file. A measure's numbers are not among them (a `Check`
    /// carries none), though `definition_hash` counts them.
    pub definition: serde_json::Value,
    pub definition_hash: String,
}
