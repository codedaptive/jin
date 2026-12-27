use serde_json::Value;

pub(crate) fn part(path: &str, value: &Value) -> String {
    match value.as_str() {
        Some(text) if !text.contains([',', '"']) => format!("{path} {}", text.replace('\\', "\\\\").replace('\n', "\\n").replace('\r', "\\r").replace('\t', "\\t")),
        _ => format!("{path} {value}"),
    }
}
