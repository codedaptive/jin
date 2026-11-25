//! savings_log_line: one line of `~/.local/state/ccjin/savings.jsonl` (spec s16).
use super::utc_rfc3339;
use crate::json::{json_count, json_text, JsonValue};

/// `{"time", "folder", "verb":"run", "output_tokens", "baseline_tokens"}` as compact JSON, no trailing newline:
/// `time` is `unix_secs` in UTC, `folder` the folder `ccjin run` ran in.
pub fn savings_log_line(unix_secs: u64, folder: &str, output_tokens: u64, baseline_tokens: u64) -> String {
    json_text(&JsonValue::Obj(vec![
        ("time".to_string(), JsonValue::Str(utc_rfc3339(unix_secs))),
        ("folder".to_string(), JsonValue::Str(folder.to_string())),
        ("verb".to_string(), JsonValue::Str("run".to_string())),
        ("output_tokens".to_string(), json_count(output_tokens)),
        ("baseline_tokens".to_string(), json_count(baseline_tokens)),
    ]))
}
