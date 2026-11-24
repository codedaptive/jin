use serde_json::{json, Value};

use super::fixture_receipt::{FIXTURE_ID, FIXTURE_TEXT};
use super::id_matches_text;

/// `FIXTURE_TEXT` with its id, `FIXTURE_ID`, the first 16 hex of its SHA-256, put in as a sealed receipt carries it.
fn sealed_value() -> Value {
    let mut value: Value = serde_json::from_str(FIXTURE_TEXT).unwrap();
    value["id"] = json!(FIXTURE_ID);
    value
}

#[test]
fn id_matches_text_holds_only_for_the_id_of_the_text_without_id_and_signature() {
    let mut edited = sealed_value();
    edited["machine"] = json!("m2");
    let mut signed_later = sealed_value();
    signed_later["signature"] = json!("00ff");
    let mut no_id = sealed_value();
    no_id.as_object_mut().unwrap().remove("id");
    for (row, value, expected) in [
        ("a sealed receipt", sealed_value(), true),
        ("a member edited", edited, false),
        ("a signature added after sealing", signed_later, true),
        ("no id", no_id, false),
    ] {
        assert_eq!(id_matches_text(&value), expected, "{row}");
    }
}
