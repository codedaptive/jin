// codechi:test zut
use super::sets_of;
use crate::support::predicates::{values, Values};
use ccsrv_db::persistence_kit::{OrderClause, RowHandle, RowStore, StoragePredicate, StorageResult, StorageRow, TypedValue::Int};

struct Versions;

impl RowStore for Versions {
    fn query(
        &self, table: &str, which: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        assert_eq!(table, "version_sets");
        let Some(StoragePredicate::In(_, ids)) = which else { panic!() };
        assert_eq!(ids, &[Int(-1), Int(7)]);
        Ok(vec![StorageRow::new(values(&[("runner", "cargo"), ("tools", "[]")], &[("id", 7)]))])
    }

    fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> { unreachable!() }
    fn insert(&self, _: &str, _: Values) -> StorageResult<RowHandle> { unreachable!() }
    fn upsert(&self, _: &str, _: Values, _: &[String]) -> StorageResult<RowHandle> { unreachable!() }
    fn update(&self, _: &str, _: Values, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
}

#[test]
fn looks_up_distinct_nonzero_versions() {
    let rows = [0, 7, -1, 7].map(|id| StorageRow::new(values(&[], &[("versions", id)])));
    assert!(sets_of(&Versions, &rows[..1]).unwrap().is_empty());
    assert_eq!(sets_of(&Versions, &rows).unwrap(), [(7, Ok(None))].into());
}
