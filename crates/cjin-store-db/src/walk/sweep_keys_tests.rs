// codechi:test zut
use super::{read_key, StorageRow};
use ccsrv_db::persistence_kit::TypedValue::{Blob, Null, Text};
use cjin_store::UnreadKind::{InputRecord, StoredRecord};

#[test]
fn damaged_member_preserves_the_group_identity_for_liveness() {
    let columns = ["name", "hash", "kind", "member"];
    let row = StorageRow::from_pairs(columns.into_iter().zip([
        Text("group".into()), Text("hash".into()), Text("file".into()), Blob(vec![0xff]),
    ]));
    let mut unread = Vec::new();
    assert_eq!(read_key("groups", columns, &row, &mut unread), [Some("group"), Some("hash"), Some("file"), None]);
    assert_eq!(unread.len(), 1);
    assert_eq!(unread[0].unread.kind, InputRecord);
    assert_eq!(unread[0].unread.name, "group");
    assert_eq!(unread[0].unread.reason, "its member cannot be read");
}

#[test]
fn damaged_hash_is_named_as_removed_without_filling_in_a_name() {
    let row = StorageRow::from_pairs([("kind", Text("file".into())), ("name", Null), ("hash", Text("h".into()))]);
    let mut unread = Vec::new();
    assert_eq!(read_key("row_hashes", ["kind", "name", "hash"], &row, &mut unread), [Some("file"), None, Some("h")]);
    assert_eq!(unread.len(), 1);
    assert_eq!(unread[0].unread.kind, StoredRecord { meaning: "the prune removed it." });
}

#[test]
fn damaged_program_is_named_as_removed_under_its_test() {
    let row = StorageRow::from_pairs([("test", Text("suite".into())), ("program", Null)]);
    let mut unread = Vec::new();
    assert_eq!(read_key("test_programs", ["test", "program"], &row, &mut unread), [Some("suite"), None]);
    assert_eq!(unread.len(), 1);
    assert_eq!(unread[0].unread.kind, StoredRecord { meaning: "the prune removed it." });
    assert_eq!(unread[0].unread.name, "suite");
}
