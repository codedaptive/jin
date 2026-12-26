use serde_json::Value;

pub(super) fn test_line(test: &Value) -> String {
    let word = |name: &str| test[name].as_str().unwrap_or("");
    let reason = test["reason"].as_str().map(|reason| format!(" ({reason})")).unwrap_or_default();
    format!("{} {} {}{reason}\n", word("file"), word("outcome"), word("test"))
}
