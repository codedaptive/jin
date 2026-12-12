use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Reach {
    pub base: String,
    pub tests: Vec<String>,
    pub base_receipt: serde_json::Value,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub completeness: Vec<String>,
}
