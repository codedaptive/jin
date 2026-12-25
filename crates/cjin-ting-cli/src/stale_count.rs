use serde_json::Value;

pub(crate) fn stale_count(status: &Value) -> u64 {
    ["added", "modified", "removed"]
        .iter()
        .filter_map(|key| status["pendingChanges"][key].as_u64())
        .fold(0, u64::saturating_add)
        .max(status["index"]["filesNeedingReindex"].as_u64().unwrap_or(0))
}
