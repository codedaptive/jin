use serde_json::Value;

use super::fixture_receipt::{fixture_receipt, FIXTURE_ID, FIXTURE_TEXT};
use super::{seal_receipt, Receipt};

#[test]
fn sealing_sets_the_id() {
    assert_eq!(seal_receipt(fixture_receipt()).receipt.id, FIXTURE_ID);
}

#[test]
fn the_text_is_pretty_sorted_json_with_a_trailing_newline() {
    let sealed = seal_receipt(fixture_receipt());
    assert!(sealed.text.starts_with("{\n  \"check\": {\n    \"definition\": {\n"), "{}", sealed.text);
    assert!(sealed.text.contains("\n  \"id\": \"6eaa04fe3e6e095c\",\n"), "{}", sealed.text);
    assert!(sealed.text.ends_with("}\n"));
    assert!(!sealed.text.ends_with("\n\n"));
}

#[test]
fn the_text_holds_the_id_and_otherwise_the_text_without_id() {
    let sealed = seal_receipt(fixture_receipt());
    let mut value: Value = serde_json::from_str(&sealed.text).unwrap();
    assert_eq!(value["id"], FIXTURE_ID);
    value.as_object_mut().unwrap().remove("id");
    assert_eq!(value.to_string(), FIXTURE_TEXT);
}

#[test]
fn the_text_reads_back_as_the_sealed_receipt() {
    let sealed = seal_receipt(fixture_receipt());
    let back: Receipt = serde_json::from_str(&sealed.text).unwrap();
    assert_eq!(back, sealed.receipt);
}

#[test]
fn sealing_a_sealed_receipt_again_changes_nothing() {
    let sealed = seal_receipt(fixture_receipt());
    assert_eq!(seal_receipt(sealed.receipt.clone()), sealed);
}
