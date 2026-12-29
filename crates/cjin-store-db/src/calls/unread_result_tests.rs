// codechi:test zut
use super::unread_result;
use ccsrv_db::persistence_kit::TypedValue::{Int, Text};
use cjin_store::UnreadKind;

#[test]
fn unread_result_carries_the_raw_identity_and_the_test() {
    let unmet = unread_result(Some(Text("r1".into())), Some(Int(4)), "a", "meaning.", "unreadable time");
    assert_eq!(unmet.key, vec![Some(Text("result".into())), Some(Text("r1".into())), Some(Int(4))]);
    assert_eq!(unmet.unread.kind, UnreadKind::ResultRecord { id: Some("r1".into()), serial: Some(4), meaning: "meaning." });
    assert_eq!(unmet.unread.name, "a");
    assert_eq!(unmet.unread.reason, "unreadable time");
}

#[test]
fn unread_result_substitutes_nothing_for_a_damaged_identity() {
    let unmet = unread_result(Some(Int(9)), Some(Text("x".into())), "", "meaning.", "unreadable id");
    assert_eq!(unmet.key, vec![Some(Text("result".into())), Some(Int(9)), Some(Text("x".into()))]);
    assert_eq!(unmet.unread.kind, UnreadKind::ResultRecord { id: None, serial: None, meaning: "meaning." });
    assert_eq!(unmet.unread.name, "the store's results");
}
