use super::State;
use std::collections::HashMap;

pub(super) fn receipt_commits_of(state: &State, node: &str, level: &str) -> Vec<(String, Option<String>)> {
    let mut has_commit: HashMap<_, _> = state.receipts.iter()
        .filter(|(_, receipt)| receipt.node == node && receipt.level == level)
        .map(|(id, _)| (id.as_str(), false)).collect();
    let mut rows = Vec::new();
    for (id, commit) in state.receipt_commits.iter().rev() {
        if let Some(found) = has_commit.get_mut(id.as_str()) {
            *found = true;
            rows.push((id.clone(), Some(commit.clone())));
        }
    }
    for (id, _) in state.receipts.iter().rev() {
        if has_commit.get(id.as_str()) == Some(&false) {
            rows.push((id.clone(), None));
        }
    }
    rows
}
