use super::unread_stored;
use ccsrv_db::persistence_kit::TypedValue::{Int, Null, Text};
use cjin_store::{Unread, UnreadKind};

#[test]
fn unread_stored_keys_only_by_table_and_raw_identity() {
    let first = unread_stored("commit_rows", vec![Some(Int(3)), None], "a", "it is left as it is.", "it has no kind");
    assert_eq!(first.key, vec![Some(Text("stored".into())), Some(Text("commit_rows".into())), Some(Int(3)), None]);
    for (table, identity, same) in [
        ("commit_rows", vec![Some(Int(3)), None], true),
        ("commit_rows", vec![Some(Int(3)), Some(Null)], false),
        ("call_rows", vec![Some(Int(3)), None], false),
    ] {
        let other = unread_stored(table, identity, "b", "it is not shown.", "its hash cannot be read");
        assert_eq!(first.key == other.key, same, "{table}: {:?}", other.key);
        assert_eq!(other.unread, Unread {
            kind: UnreadKind::StoredRecord { meaning: "it is not shown." },
            name: "b".into(),
            reason: "its hash cannot be read".into(),
        });
    }
}
