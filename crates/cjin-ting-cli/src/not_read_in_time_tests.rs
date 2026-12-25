// codechi:test zut
use crate::not_read_in_time::not_read_in_time;
use serde_json::json;

#[test]
fn late_fields_in_read_order() {
    for (answer, expected) in [
        (json!({}), Some(vec![])),
        (json!({"notReadInTime": null}), Some(vec![])),
        (json!({"notReadInTime": []}), Some(vec![])),
        (json!({"notReadInTime": ["pending", "fresh"]}), Some(vec!["fresh", "pending"])),
        (json!({"notReadInTime": ["headCount", "pending"]}), Some(vec!["pending"])),
        (json!({"notReadInTime": "fresh"}), None),
        (json!({"notReadInTime": ["fresh", 1]}), None),
    ] {
        assert_eq!(not_read_in_time(&answer, &["fresh", "pending"]), expected, "{answer}");
    }
}
