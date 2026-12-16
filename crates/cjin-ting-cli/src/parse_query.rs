use cjin_ting::{Declaration, TingError};
use serde::Deserialize;

#[derive(Deserialize)]
struct Answer {
    results: Vec<Found>,
}

#[derive(Deserialize)]
struct Found {
    node: Node,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Node {
    kind: String,
    name: String,
    qualified_name: String,
    file_path: String,
}

/// The functions and methods named exactly `name` in a `ccting query --json` answer, in its order.
pub fn parse_query(text: &str, name: &str) -> Result<Vec<Declaration>, TingError> {
    let answer: Answer = serde_json::from_str(text).map_err(|e| TingError::Other(e.to_string()))?;
    Ok(answer.results.into_iter().map(|found| found.node)
        .filter(|node| node.name == name && matches!(node.kind.as_str(), "function" | "method"))
        .map(|node| Declaration { path: node.file_path, qualified: node.qualified_name }).collect())
}
