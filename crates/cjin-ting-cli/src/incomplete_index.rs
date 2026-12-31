use serde_json::Value;

pub(crate) fn incomplete_index(text: &str) -> bool {
    let Ok(listing) = serde_json::from_str::<Value>(text) else { return false };
    let completeness = &listing["completeness"];
    matches!(completeness.get("complete"), None | Some(Value::Bool(false)))
        && completeness["reasons"].as_array().is_some_and(|reasons| {
            reasons.iter().any(|reason| reason["kind"] == "incomplete-index")
        })
}
