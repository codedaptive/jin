// codechi:test zut
use super::*;
use ccsrv_db::persistence_kit::TypedValue::Text;
use cjin_store::UnreadKind;

#[test]
fn name_unreadable_says_what_the_call_did() {
    let found = [Int(1), Int(2), Text("x".into())].map(|serial| Unreadable {
        id: Some(Text("r".into())), serial: Some(serial), reason: "unreadable time".into(),
    });
    let mut unread = Vec::new();
    name_unreadable(found.into(), "a", &BTreeSet::from([1]), &mut unread);
    let kinds: Vec<_> = unread.into_iter().map(|unmet| unmet.unread.kind).collect();
    let expected: Vec<_> = [(Some(1), PRUNE_REMOVED), (Some(2), KEPT_RESULT), (None, KEPT_RESULT)].into_iter()
        .map(|(serial, meaning)| UnreadKind::ResultRecord { id: Some("r".into()), serial, meaning }).collect();
    assert_eq!(kinds, expected);
}
