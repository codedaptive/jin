use cjin_ting::{Declaration, NotReady, TingError};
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

pub fn parse_query(text: &str, name: &str, limit: usize) -> Result<Result<Vec<Declaration>, NotReady>, TingError> {
    let answer: Answer = serde_json::from_str(text).map_err(|e| TingError::Other(e.to_string()))?;
    if answer.results.len() >= limit {
        return Ok(Err(NotReady::CutShort(format!(
            "ccting query cut its answer short at {limit} results for the declarations of {name}"
        ))));
    }
    Ok(Ok(answer.results.into_iter().map(|found| found.node)
        .filter(|node| node.name == name && matches!(node.kind.as_str(), "function" | "method"))
        .map(|node| Declaration { path: node.file_path, qualified: node.qualified_name }).collect()))
}
