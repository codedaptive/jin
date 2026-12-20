// codechi:test zut
use super::missed::missed;
use serde_json::json;

#[test]
fn missed_answers_json_or_returns_the_fault() {
    for (name, json_mode, expected) in [
        ("json", true, Ok(("{\"kind\":\"not-found\"}\n".to_string(), Some("fault".to_string())))),
        ("text", false, Err("fault".to_string())),
    ] {
        assert_eq!(missed(json_mode, json!({"kind": "not-found"}), "fault".into()), expected, "{name}");
    }
}
