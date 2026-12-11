//! verdict_leaders: the checks with the most of one verdict in a window of the record of runs (spec s16).
use crate::savings::unix_from_rfc3339;
use serde_json::Value;
use std::collections::BTreeMap;

/// How many checks a summary names per verdict.
const LEADERS: usize = 3;

/// Over the lines of the record of runs `log` with `top` == `top` and `from_unix <= time < until_unix`, how often each
/// check that ran (its entry's `answered` not true) had `verdict`, the word runs.jsonl writes (`verdict_word`), by
/// check id: the highest count first, then by id; at most 3. A line that does not parse is skipped.
pub fn verdict_leaders(log: &str, top: &str, from_unix: u64, until_unix: u64, verdict: &str) -> Vec<(String, u64)> {
    let mut counts: BTreeMap<String, u64> = BTreeMap::new();
    let lines = log.lines().filter_map(|line| serde_json::from_str::<Value>(line).ok()).filter(|line| {
        line["top"].as_str() == Some(top)
            && line["time"].as_str().and_then(unix_from_rfc3339).is_some_and(|t| (from_unix..until_unix).contains(&t))
    });
    for line in lines {
        for check in line["checks"].as_array().into_iter().flatten() {
            if check["answered"].as_bool() != Some(true) && check["verdict"].as_str() == Some(verdict) {
                *counts.entry(check["id"].as_str().unwrap_or("").to_owned()).or_default() += 1;
            }
        }
    }
    let mut leaders: Vec<(String, u64)> = counts.into_iter().collect();
    leaders.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    leaders.truncate(LEADERS);
    leaders
}
