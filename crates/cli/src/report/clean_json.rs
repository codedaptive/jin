//! clean_json: `ccjin clean`'s JSON answer.
use crate::json::{json_count, json_text, JsonValue};
use receipts::{SweepFailure, Swept};

/// `ccjin clean`'s answer as one object on one line, then "\n": verb, older_than_ms, logs (the paths in
/// `swept.removed` under `.jin/logs/`), moved_results (the rest), each in the given order, then, only when
/// `swept.failed` is not empty, failed (one `{"path", "why"}` object per failure, in order), then exit `code` and `next`.
pub fn clean_json(swept: &Swept, older_than_ms: u64, code: u8, next: &str) -> String {
    let (logs, moved): (Vec<&String>, Vec<&String>) =
        swept.removed.iter().partition(|path| path.starts_with(".jin/logs/"));
    let mut members = vec![
        member("verb", JsonValue::Str("clean".to_owned())),
        member("older_than_ms", json_count(older_than_ms)),
        member("logs", paths(&logs)),
        member("moved_results", paths(&moved)),
    ];
    if !swept.failed.is_empty() {
        members.push(member("failed", JsonValue::Arr(swept.failed.iter().map(failure).collect())));
    }
    members.push(member("exit", JsonValue::Int(i64::from(code))));
    members.push(member("next", JsonValue::Str(next.to_owned())));
    format!("{}\n", json_text(&JsonValue::Obj(members)))
}

fn failure(failed: &SweepFailure) -> JsonValue {
    JsonValue::Obj(vec![
        member("path", JsonValue::Str(failed.path.clone())),
        member("why", JsonValue::Str(failed.why.clone())),
    ])
}

fn paths(paths: &[&String]) -> JsonValue {
    JsonValue::Arr(paths.iter().map(|path| JsonValue::Str((*path).clone())).collect())
}

fn member(key: &str, value: JsonValue) -> (String, JsonValue) {
    (key.to_owned(), value)
}
