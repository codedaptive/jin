// codechi:test zut
use super::{env_digest_pending, RowStore};
use crate::predicates::{values, Values};
use ccsrv_db::persistence_kit::{OrderClause, RowHandle, StoragePredicate, StorageResult, StorageRow};

struct Slots(&'static str, Option<i64>);

impl RowStore for Slots {
    fn query(
        &self, table: &str, _: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        Ok(self.1.filter(|_| table == self.0).map(|slot| StorageRow::new(values(&[], &[("slot", slot)]))).into_iter().collect())
    }

    fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> { unreachable!() }
    fn insert(&self, _: &str, _: Values) -> StorageResult<RowHandle> { unreachable!() }
    fn upsert(&self, _: &str, _: Values, _: &[String]) -> StorageResult<RowHandle> { unreachable!() }
    fn update(&self, _: &str, _: Values, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
}

#[test]
fn pending_only_while_its_own_table_holds_a_row() {
    for (label, table, slot, expected) in [
        ("no row", "env_digest_pending", None, None),
        ("to rewrite", "env_digest_pending", Some(0), Some(0)),
        ("to vacuum", "env_digest_pending", Some(1), Some(1)),
        ("a row of another table", "call_ids", Some(1), None),
    ] {
        assert_eq!(env_digest_pending(&Slots(table, slot)).unwrap(), expected, "{label}");
    }
}
