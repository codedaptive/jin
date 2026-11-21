use super::fixture_receipt::{fixture_receipt, FIXTURE_TEXT};
use super::receipt_text_without_id;

#[test]
fn the_text_is_compact_sorted_and_has_no_id() {
    assert_eq!(receipt_text_without_id(&fixture_receipt()), FIXTURE_TEXT);
}

#[test]
fn the_id_field_does_not_change_the_text() {
    let mut receipt = fixture_receipt();
    receipt.id = "0123456789abcdef".into();
    assert_eq!(receipt_text_without_id(&receipt), FIXTURE_TEXT);
}
