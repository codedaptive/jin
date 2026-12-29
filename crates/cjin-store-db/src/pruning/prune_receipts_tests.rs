use super::child_scope;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{Blob, Text}};
use cjin_store::{Unread, UnreadKind};

#[test]
fn unreadable_child_scopes_never_queue_an_empty_scope() {
    for (node, level, expected, name, reason) in [
        (Text("z".into()), Text("zut".into()), Some(("z".into(), "zut".into())), "", ""),
        (Blob(vec![1]), Text("zut".into()), None, "? zut ?", "its node cannot be read"),
        (Text("z".into()), Blob(vec![2]), None, "z ? ?", "its level cannot be read"),
    ] {
        let row = StorageRow { values: [
            ("id".into(), Text("child".into())), ("node".into(), node), ("level".into(), level),
        ].into() };
        let mut unread = Vec::new();
        assert_eq!(child_scope(&row, &mut unread), expected, "{name}");
        if expected.is_some() {
            assert!(unread.is_empty());
            continue;
        }
        assert_eq!(unread.len(), 1);
        assert_eq!(unread[0].key, vec![Some(Text("receipts".into())), Some(Text("child".into()))]);
        assert_eq!(unread[0].unread, Unread { kind: UnreadKind::Receipt, name: name.into(), reason: reason.into() });
    }
}
