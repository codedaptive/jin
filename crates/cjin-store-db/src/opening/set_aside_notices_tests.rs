// codechi:test zut
use super::set_aside_notices;
use crate::support::predicates::{keys, values, Values};
use ccsrv_db::persistence_kit::{OrderClause, RowHandle, RowStore, StoragePredicate, StorageResult};
use ccsrv_db::persistence_kit::{StorageRow, TableDeclaration, TypedValue::{Blob, Null, Text}};
use cjin_store::UnreadKind;

struct Paths;

impl RowStore for Paths {
    fn query(
        &self, _: &str, which: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        let Some(StoragePredicate::And(parts)) = which else { return Ok(vec![]) };
        let found = parts.iter().any(|part| matches!(part,
            StoragePredicate::Eq(column, Text(value)) if column.name == "hash" && value == "raw"
        ));
        Ok(if found { vec![StorageRow::new(values(&[("test", "suite"), ("key", "k")], &[]))] } else { vec![] })
    }

    fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> { unreachable!() }
    fn insert(&self, _: &str, _: Values) -> StorageResult<RowHandle> { unreachable!() }
    fn upsert(&self, _: &str, _: Values, _: &[String]) -> StorageResult<RowHandle> { unreachable!() }
    fn update(&self, _: &str, _: Values, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
}

#[test]
fn the_old_path_supplies_the_owner_but_the_surviving_key_identifies_the_notice() {
    let table = TableDeclaration::new("row_hashes", vec![], keys(&["kind", "name", "hash"]));
    let row = StorageRow::new(values(&[("kind", "env"), ("name", "VAR"), ("hash", "raw")], &[]));
    let notice = set_aside_notices(&Paths, &table, "hash", &row, Some(&Text("digest".into()))).unwrap().unwrap();
    assert_eq!(notice.unread.name, "suite");
    assert_eq!(notice.key, ["stored", "row_hashes", "env", "VAR", "digest"].map(|s| Some(Text(s.into()))));
}

#[test]
fn missing_values_are_damage_but_written_unset_markers_are_silent() {
    let table = TableDeclaration::new("receipt_caller_env", vec![], keys(&["receipt", "name"]));
    for (cell, damaged) in [(None, true), (Some(Null), true), (Some(Text("-".into())), false), (Some(Blob(vec![b'-'])), false)] {
        let mut row = values(&[("receipt", "r"), ("name", "LANG")], &[]);
        if let Some(value) = cell { row.insert("value".into(), value); }
        let notice = set_aside_notices(&Paths, &table, "value", &StorageRow::new(row), None).unwrap();
        assert_eq!(notice.is_some(), damaged);
        if let Some(notice) = notice {
            assert_eq!(notice.unread.name, "LANG");
            assert_eq!(notice.unread.kind, UnreadKind::StoredRecord { meaning: "it is left as it is." });
            assert_eq!(notice.unread.reason, "it has no value");
        }
    }
}
