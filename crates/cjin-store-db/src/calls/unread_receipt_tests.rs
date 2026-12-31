// codechi:test zut
use super::unread_receipt;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{Blob, Text}};
use cjin_store::{Unread, UnreadKind};

#[test]
fn unread_receipt_names_the_node_and_keys_by_raw_receipt_id() {
    for (id, cell, parts, name, expected_id) in [
        ("id", Text("r".into()), vec![("node", Text("zone:a".into())), ("level", Text("zut".into())),
            ("code", Text("c1".into()))], "zone:a zut c1", Text("r".into())),
        ("id", Blob(vec![1]), vec![("node", Blob(vec![255])), ("level", Text("zut".into())),
            ("code", Text("c1".into()))], "? zut c1", Blob(vec![1])),
        ("id", Text("r".into()), vec![("node", Text("zone:a".into())), ("level", Text("zut".into()))],
            "zone:a zut ?", Text("r".into())),
        ("receipt", Text("r".into()), vec![], "? ? ?", Text("r".into())),
        ("receipt", Blob(vec![1]), vec![], "? ? ?", Blob(vec![1])),
        ("receipt", Blob(vec![2]), vec![], "? ? ?", Blob(vec![2])),
    ] {
        let mut row = StorageRow { values: [(id.into(), cell)].into() };
        for (column, value) in parts { row.values.insert(column.into(), value); }
        let found = unread_receipt(&row, id, "its id cannot be read");
        assert_eq!(found.key, vec![Some(Text("receipts".into())), Some(expected_id)], "{name}");
        assert_eq!(found.unread, Unread {
            kind: UnreadKind::Receipt, name: name.into(), reason: "its id cannot be read".into(),
        });
    }
}
