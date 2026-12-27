use serde_json::Value;

pub(crate) fn is_late(v: &Value, name: &str) -> bool {
    let path = match name {
        "state" => "index.state",
        "reindexRecommended" => "index.reindexRecommended",
        "filesNeedingReindex" => "index.filesNeedingReindex",
        _ => name,
    };
    v["notReadInTime"].as_array().filter(|parts| parts.iter().all(Value::is_string)).is_some_and(|parts| {
        parts.iter().filter_map(Value::as_str).any(|part| {
            part == name || part == path || path.strip_prefix(part).is_some_and(|rest| rest.starts_with('.'))
        })
    })
}
