// codechi:test zut
use super::{holder_of, reader_of, Unmet};
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{self, Blob, Int, Null, Text}};
use cjin_store::UnreadKind;

fn said(unmet: Unmet) -> (UnreadKind, String, String) {
    (unmet.unread.kind, unmet.unread.name, unmet.unread.reason)
}

fn error<T>(kind: UnreadKind, name: &str, reason: &str) -> Result<T, (UnreadKind, String, String)> {
    Err((kind, name.into(), reason.into()))
}

fn reader(test: TypedValue, key: TypedValue) -> StorageRow {
    StorageRow::from_pairs([("test", test), ("key", key)])
}

#[test]
fn a_damaged_reader_is_named_by_its_test_when_readable_else_by_its_target() {
    for (row, expected) in [
        (reader(Text("t1".into()), Text("k1".into())), Ok(("t1".into(), "k1".into()))),
        (reader(Blob(vec![0xff]), Text("k1".into())), error(UnreadKind::StoredRecord { meaning: "it is missing." }, "file.rs", "its test cannot be read")),
        (reader(Text("t1".into()), Null), error(UnreadKind::InputRecord, "t1", "it has no key")),
        (reader(Int(7), Blob(vec![0xff])), error(UnreadKind::StoredRecord { meaning: "it is missing." }, "file.rs", "its test cannot be read; its key cannot be read")),
    ] {
        assert_eq!(reader_of(&row, "file.rs").map_err(said), expected, "{row:?}");
    }
}

#[test]
fn a_damaged_key_on_a_readable_test_has_the_input_link_identity() {
    for key in [Null, Blob(vec![0xff])] {
        let missing = reader_of(&reader(Text("t1".into()), key.clone()), "file.rs").unwrap_err();
        assert_eq!(missing.unread.kind, UnreadKind::InputRecord);
        assert_eq!(missing.key, [
            Text("inputs".into()), Text("input_links".into()), Text("test".into()), Text("t1".into()), key,
        ].map(Some));
    }
}

#[test]
fn each_damaged_reader_is_a_record_of_its_own() {
    let identity = |key: &str| reader_of(&reader(Null, Text(key.into())), "file.rs").err().map(|unmet| unmet.key);
    assert!(identity("k1") != identity("k2"));
}

#[test]
fn a_damaged_holder_is_named_and_not_answered() {
    let holder = |name, hash| StorageRow::from_pairs([("name", name), ("hash", hash)]);
    for (row, expected) in [
        (holder(Text("group-one".into()), Text("g1".into())), Ok(("group-one".into(), "g1".into()))),
        (holder(Text("group-one".into()), Blob(vec![0xff])), error(UnreadKind::StoredRecord { meaning: "it is missing." }, "group-one", "its hash cannot be read")),
        (holder(Blob(vec![0xff]), Text("g1".into())), error(UnreadKind::StoredRecord { meaning: "it is missing." }, "the store's groups", "its name cannot be read")),
    ] {
        assert_eq!(holder_of(&row).map_err(said), expected, "{row:?}");
    }
}
