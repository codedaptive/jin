use std::collections::BTreeMap;

use serde_json::Value;

use super::{repository_name, unix_from_rfc3339};

/// The estimated tokens saved in the savings log `log` for the window `since_unix <= time < until_unix` (spec s16):
/// whether any line reads, the total of each line's `baseline_tokens` less its `output_tokens` (0 where the output is
/// the larger), and the same per repository, named by its top folder's name only and sorted by name. A line that is
/// not JSON or has no readable `time` is skipped; a missing number counts as 0; a line with no `top` counts in the
/// total only.
pub fn tokens_saved_from(log: &str, since_unix: u64, until_unix: u64) -> (bool, u64, Vec<(String, u64)>) {
    let mut recorded = false;
    let mut total = 0;
    let mut repositories: BTreeMap<String, u64> = BTreeMap::new();
    for line in log.lines().filter_map(|text| serde_json::from_str::<Value>(text).ok()) {
        let Some(time) = line["time"].as_str().and_then(unix_from_rfc3339) else { continue };
        recorded = true;
        if !(since_unix..until_unix).contains(&time) {
            continue;
        }
        let tokens = |key: &str| line[key].as_u64().unwrap_or(0);
        let saved = tokens("baseline_tokens").saturating_sub(tokens("output_tokens"));
        total += saved;
        if let Some(top) = line["top"].as_str() {
            *repositories.entry(repository_name(top)).or_default() += saved;
        }
    }
    (recorded, total, repositories.into_iter().collect())
}
