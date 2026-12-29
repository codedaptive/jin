// codechi:test zut
use super::set_aside_notices;
use crate::support::predicates::{keys, values, Values};
use ccsrv_db::persistence_kit::{OrderClause, RowHandle, RowStore, StoragePredicate, StorageResult};
use ccsrv_db::persistence_kit::{StorageRow, TableDeclaration, TypedValue::Text};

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
    let row = |hash| values(&[("kind", "env"), ("name", "VAR"), ("hash", hash)], &[]);
    let notices = set_aside_notices(&Paths, &table, "hash", &[(row("raw"), row("digest"))]).unwrap();
    assert_eq!(notices.len(), 1);
    assert_eq!(notices[0].unread.name, "suite");
    assert_eq!(notices[0].key, ["stored", "row_hashes", "env", "VAR", "digest"].map(|s| Some(Text(s.into()))));
}
