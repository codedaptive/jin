use super::fixture_receipt::{fixture_receipt, FIXTURE_ID};
use super::receipt_id;

#[test]
fn the_id_is_the_hash_of_the_text_without_id() {
    assert_eq!(receipt_id(&fixture_receipt()), FIXTURE_ID);
}

#[test]
fn the_id_field_itself_does_not_change_the_id() {
    let mut receipt = fixture_receipt();
    receipt.id = "ffffffffffffffff".into();
    assert_eq!(receipt_id(&receipt), FIXTURE_ID);
}

#[test]
fn any_other_change_changes_the_id() {
    let mut reason = fixture_receipt();
    reason.outcome.reason.push('!');
    let mut started = fixture_receipt();
    started.time.started_ms += 1;
    let mut platform = fixture_receipt();
    platform.platform = "macos-arm64".into();
    for changed in [reason, started, platform] {
        assert_ne!(receipt_id(&changed), FIXTURE_ID);
    }
}
