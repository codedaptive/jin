use serde_json::json;

use super::value_text_without_id;

#[test]
fn only_the_top_level_id_is_left_out_and_keys_are_sorted() {
    let value = json!({"z": 1, "id": "x", "a": {"id": "inner", "b": [2]}});
    assert_eq!(value_text_without_id(&value), r#"{"a":{"b":[2],"id":"inner"},"z":1}"#);
}

#[test]
fn a_value_that_is_not_an_object_is_written_as_it_is() {
    assert_eq!(value_text_without_id(&json!([1, "id"])), r#"[1,"id"]"#);
}
