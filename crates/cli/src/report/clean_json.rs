//! clean_json: `ccjin clean`'s JSON answer.
use crate::json::{json_count, json_text, JsonValue};

/// `ccjin clean`'s answer as one object on one line, then "\n": verb, older_than_ms, logs (the paths in `removed`
/// under `.jin/logs/`), moved_results (the rest), each in the given order, then exit `code` and `next`.
pub fn clean_json(removed: &[String], older_than_ms: u64, code: u8, next: &str) -> String {
    let (logs, moved): (Vec<&String>, Vec<&String>) =
        removed.iter().partition(|path| path.starts_with(".jin/logs/"));
    let members = vec![
        member("verb", JsonValue::Str("clean".to_owned())),
        member("older_than_ms", json_count(older_than_ms)),
        member("logs", paths(&logs)),
        member("moved_results", paths(&moved)),
        member("exit", JsonValue::Int(i64::from(code))),
        member("next", JsonValue::Str(next.to_owned())),
    ];
    format!("{}\n", json_text(&JsonValue::Obj(members)))
}

fn paths(paths: &[&String]) -> JsonValue {
    JsonValue::Arr(paths.iter().map(|path| JsonValue::Str((*path).clone())).collect())
}

fn member(key: &str, value: JsonValue) -> (String, JsonValue) {
    (key.to_owned(), value)
}
