// codechi:test zut
use super::{env_digest_pending, RowStore};
use crate::support::predicates::Values;
use ccsrv_db::persistence_kit::{
    OrderClause, RowHandle, StoragePredicate, StorageResult, StorageRow, TypedValue::{self, Int, Text},
};

struct Slots(&'static str, Option<TypedValue>);

impl RowStore for Slots {
    fn query(
        &self, table: &str, _: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        let slot = self.1.clone().filter(|_| table == self.0);
        Ok(slot.map(|slot| StorageRow::new(Values::from([("slot".to_string(), slot)]))).into_iter().collect())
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
        ("to rewrite", "env_digest_pending", Some(Int(0)), Some(Ok(0))),
        ("to vacuum", "env_digest_pending", Some(Int(1)), Some(Ok(1))),
        ("a row of another table", "call_ids", Some(Int(1)), None),
        ("a step that is text", "env_digest_pending", Some(Text("1".into())), Some(Err("its step cannot be read".into()))),
    ] {
        assert_eq!(env_digest_pending(&Slots(table, slot)).unwrap(), expected, "{label}");
    }
}
