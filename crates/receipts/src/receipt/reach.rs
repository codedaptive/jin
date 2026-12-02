use serde::{Deserialize, Serialize};

/// The reach member of a reach run's receipt (spec s7 `selection` row, s13): the base commit, the test files
/// selected, and the base's whole-run receipt carried whole as its JSON. The field names are its JSON keys.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Reach {
    /// The commit the run reached from.
    pub base: String,
    /// The test files the run selected; empty when nothing reaches the change.
    pub tests: Vec<String>,
    /// The base's whole-run receipt, its JSON as read from the base commit.
    pub base_receipt: serde_json::Value,
}
