use super::{utc_rfc3339, RunsCall, RunsCheck};
use crate::json::{json_count, json_text, JsonValue};

/// One `ccjin run` call as its compact JSON line in runs.jsonl, without a newline (spec s16): `time` (`unix_secs`
/// in UTC), `top` (null when no store was opened), `folder`, `session` (left out when None or empty) and `checks`,
/// each with its id, receipt, answered, verdict, `started_ms` and `wall_seconds` (null where unknown).
pub fn runs_line(unix_secs: u64, folder: &str, session: Option<&str>, call: &RunsCall) -> String {
    let mut members = vec![
        ("time".to_string(), JsonValue::Str(utc_rfc3339(unix_secs))),
        ("top".to_string(), call.top.clone().map_or(JsonValue::Null, JsonValue::Str)),
        ("folder".to_string(), JsonValue::Str(folder.to_string())),
    ];
    if let Some(s) = session.filter(|s| !s.is_empty()) {
        members.push(("session".to_string(), JsonValue::Str(s.to_string())));
    }
    members.push(("checks".to_string(), JsonValue::Arr(call.checks.iter().map(check_value).collect())));
    json_text(&JsonValue::Obj(members))
}

/// One check of the line, its members in the record's order. A wall that is not finite is null: JSON has no
/// NaN or infinity, and a line that does not parse would drop the whole call from `ccjin stats`.
fn check_value(check: &RunsCheck) -> JsonValue {
    let wall = check.wall_seconds.filter(|w| w.is_finite());
    JsonValue::Obj(vec![
        ("id".to_string(), JsonValue::Str(check.check.clone())),
        ("receipt".to_string(), check.receipt.clone().map_or(JsonValue::Null, JsonValue::Str)),
        ("answered".to_string(), JsonValue::Bool(check.answered)),
        ("verdict".to_string(), JsonValue::Str(check.verdict.clone())),
        ("started_ms".to_string(), check.started_ms.map_or(JsonValue::Null, json_count)),
        ("wall_seconds".to_string(), wall.map_or(JsonValue::Null, JsonValue::Num)),
    ])
}
