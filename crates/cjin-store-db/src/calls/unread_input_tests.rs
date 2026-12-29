use super::unread_input;
use ccsrv_db::persistence_kit::TypedValue::{Int, Null, Text};
use cjin_store::{Unread, UnreadKind};

#[test]
fn unread_input_keys_only_by_table_and_raw_identity() {
    let first = unread_input("input_rows", vec![Some(Int(3)), None], "a", "it has no kind");
    assert_eq!(first.key, vec![Some(Text("inputs".into())), Some(Text("input_rows".into())), Some(Int(3)), None]);
    for (table, identity, same) in [
        ("input_rows", vec![Some(Int(3)), None], true),
        ("input_rows", vec![Some(Int(3)), Some(Null)], false),
        ("input_links", vec![Some(Int(3)), None], false),
    ] {
        let other = unread_input(table, identity, "b", "its hash cannot be read");
        assert_eq!(first.key == other.key, same, "{table}: {:?}", other.key);
        assert_eq!(other.unread, Unread {
            kind: UnreadKind::InputRecord, name: "b".into(), reason: "its hash cannot be read".into(),
        });
    }
}
