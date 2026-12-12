use serde_json::json;

use super::fixture_receipt::{fixture_receipt, FIXTURE_ID};
use super::{receipt_id, receipt_text_without_id, Reach};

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

#[test]
fn a_reach_member_is_in_the_text_and_the_id_only_when_present() {
    let reach = Reach {
        base: "c0de".into(),
        tests: vec!["tests/a.rs".into()],
        base_receipt: json!({"id": "x"}),
        completeness: Vec::new(),
    };
    let legacy = super::fixture_receipt::FIXTURE_TEXT.replace(
        r#""selection":"all""#,
        r#""reach":{"base":"c0de","base_receipt":{"id":"x"},"tests":["tests/a.rs"]},"selection":"all""#,
    );
    for (member, has_reach) in [(None, false), (Some(reach), true)] {
        let mut receipt = fixture_receipt();
        receipt.reach = member;
        let text = receipt_text_without_id(&receipt);
        assert_eq!(text.contains("\"reach\":"), has_reach, "{text}");
        assert_eq!(receipt_id(&receipt) == FIXTURE_ID, !has_reach, "{text}");
        if has_reach {
            assert_eq!(receipt_id(&receipt), super::id_of_text(&legacy));
        }
    }
}
