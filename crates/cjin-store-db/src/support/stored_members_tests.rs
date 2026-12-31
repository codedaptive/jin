// codechi:test zut
use super::whole_group;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{self, Blob, Int, Null, Text}};
use cjin_rows::Row;
use cjin_store::UnreadKind;

fn member(kind: TypedValue, member: TypedValue, hash: TypedValue) -> StorageRow {
    StorageRow::from_pairs([
        ("name", Text("group-one".into())), ("hash", Text("group-key".into())),
        ("kind", kind), ("member", member), ("member_hash", hash),
    ])
}

#[test]
fn a_group_is_answered_whole_or_not_at_all() {
    let good = || member(Text("wt".into()), Text("file.rs".into()), Text("h1".into()));
    let bad = || member(Text("wt".into()), Text("other.rs".into()), Blob(vec![0xff]));
    let row = || Row::new("wt", "file.rs", "h1");
    let missing = |reason: &str| Err(vec![reason.to_owned()]);
    for (rows, expected) in [
        (vec![], Ok(vec![])),
        (vec![good(), good()], Ok(vec![row(), row()])),
        (vec![bad(), good()], missing("its member_hash cannot be read")),
        (vec![good(), bad()], missing("its member_hash cannot be read")),
        (vec![good(), member(Text("wt".into()), Int(7), Text("h".into()))], missing("its member cannot be read")),
        (vec![member(Null, Text("m".into()), Text("h".into())), good()], missing("it has no kind")),
    ] {
        let actual = whole_group(&rows, "group-one").map_err(|damage| {
            damage.into_iter().map(|member| {
                assert_eq!(member.unread.kind, UnreadKind::StoredRecord { meaning: "it is missing." });
                assert_eq!(member.unread.name, "group-one");
                member.unread.reason
            }).collect::<Vec<_>>()
        });
        assert_eq!(actual, expected, "{rows:?}");
    }
}

#[test]
fn damaged_members_keep_separate_record_keys_and_all_their_reasons() {
    let rows = [
        member(Text("wt".into()), Text("a.rs".into()), Blob(vec![0xff])),
        member(Text("wt".into()), Text("b.rs".into()), Blob(vec![0xff])),
        member(Null, Int(7), Blob(vec![0xff])),
    ];
    let damage = whole_group(&rows, "group-one").unwrap_err();
    assert_eq!(damage.len(), 3);
    for (record, (kind, name)) in damage.iter().zip([
        (Text("wt".into()), Text("a.rs".into())),
        (Text("wt".into()), Text("b.rs".into())),
        (Null, Int(7)),
    ]) {
        assert_eq!(record.key, [
            Text("stored".into()), Text("groups".into()), Text("group-one".into()), Text("group-key".into()), kind, name,
        ].map(Some));
    }
    assert_eq!(damage[2].unread.reason, "it has no kind; its member cannot be read; its member_hash cannot be read");
}
