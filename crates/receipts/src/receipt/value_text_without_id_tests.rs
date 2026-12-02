use serde_json::json;

use super::value_text_without_id;

#[test]
fn only_the_top_level_id_and_signature_are_left_out_and_keys_are_sorted() {
    let rows = [
        ("id", json!({"z": 1, "id": "x", "a": {"id": "inner", "b": [2]}}), r#"{"a":{"b":[2],"id":"inner"},"z":1}"#),
        (
            "signed",
            json!({"z": 1, "id": "x", "signature": "ab", "a": {"signature": "inner"}}),
            r#"{"a":{"signature":"inner"},"z":1}"#,
        ),
        ("unsigned", json!({"z": 1, "id": "x", "a": {"signature": "inner"}}), r#"{"a":{"signature":"inner"},"z":1}"#),
        ("not an object", json!([1, "id"]), r#"[1,"id"]"#),
    ];
    for (row, value, expected) in rows {
        assert_eq!(value_text_without_id(&value), expected, "{row}");
    }
}
