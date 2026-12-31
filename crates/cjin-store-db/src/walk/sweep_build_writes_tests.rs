use super::{damage, resume, StorageRow, CHUNK};
use ccsrv_db::persistence_kit::TypedValue::{self, Blob, Null, Text};
use cjin_store::UnreadKind::StoredRecord;

fn writes(unit: TypedValue, files: TypedValue) -> StorageRow {
    StorageRow::from_pairs([("unit", unit), ("files", files)])
}

#[test]
fn damage_preserves_readable_lists_and_names_each_bad_row_by_unit_only() {
    let unit = Text("pkg".into());
    for files in ["[]", r#"["out","log"]"#] {
        assert!(damage(&writes(unit.clone(), Text(files.into()))).is_none(), "{files}");
    }
    for (key, files, owner, reason) in [
        (unit.clone(), Blob(vec![0xff]), "the build writes of pkg", "its files cannot be read"),
        (unit.clone(), Text("[".into()), "the build writes of pkg", "its files cannot be parsed"),
        (unit, Text("[1]".into()), "the build writes of pkg", "its files cannot be parsed"),
        (Blob(vec![0xfe]), Text("[]".into()), "the store's build writes", "its unit cannot be read"),
        (Null, Null, "the store's build writes", "it has no unit; it has no files"),
    ] {
        let finding = damage(&writes(key.clone(), files)).unwrap();
        assert_eq!(finding.key, vec![Some(Text("stored".into())), Some(Text("build_writes".into())), Some(key)]);
        assert_eq!(finding.unread.name, owner);
        assert_eq!(finding.unread.reason, reason);
        assert_eq!(finding.unread.kind, StoredRecord { meaning: "the prune removed it." });
    }
}

#[test]
fn resume_counts_damaged_rows_and_never_skips_past_an_unreadable_unit() {
    let mut rows: Vec<_> = (0..CHUNK).map(|n| writes(Blob(n.to_be_bytes().to_vec()), Null)).collect();
    let after = [String::from("a")];
    assert_eq!(resume(&rows, &[]), Some(vec![]));
    assert_eq!(resume(&rows, &after), Some(vec!["a".into()]));
    rows[0] = writes(Text("b".into()), Text("[]".into()));
    rows[1] = writes(Text("c".into()), Null);
    assert_eq!(resume(&rows, &after), Some(vec!["c".into()]));
    assert_eq!(resume(&rows[1..], &after), None);
}
