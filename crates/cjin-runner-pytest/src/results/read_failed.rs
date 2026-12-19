use super::Reports;
use std::collections::BTreeSet;

pub(crate) fn read_failed(path: &std::path::Path) -> Reports {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    let mut out = Reports::new();
    for line in text.lines() {
        if let Ok((node, outcome, output, ms)) = serde_json::from_str::<(String, String, String, i64)>(line) {
            let entry = out.entry(node).or_insert_with(|| (outcome.clone(), String::new(), 0, BTreeSet::new()));
            if outcome == "fail" {
                entry.0 = outcome;
            }
            entry.1 = [entry.1.as_str(), output.as_str()].iter().filter(|t| !t.is_empty()).copied().collect::<Vec<_>>().join("\n");
            entry.2 += ms;
        }
    }
    out
}
