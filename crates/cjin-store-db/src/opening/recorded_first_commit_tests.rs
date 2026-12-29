// codechi:test zut
use super::{recorded_first_commit, RowStore};
use crate::support::predicates::Values;
use ccsrv_db::persistence_kit::{OrderClause, RowHandle, StoragePredicate, StorageResult, StorageRow, TypedValue};

struct Identity(Option<TypedValue>);

impl RowStore for Identity {
    fn query(
        &self, table: &str, _: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        assert_eq!(table, "store_identity");
        Ok(self.0.iter().map(|cell| {
            StorageRow::new(Values::from([("slot".into(), TypedValue::Int(0)), ("first_commit".into(), cell.clone())]))
        }).collect())
    }

    fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> { unreachable!() }
    fn insert(&self, _: &str, _: Values) -> StorageResult<RowHandle> { unreachable!() }
    fn upsert(&self, _: &str, _: Values, _: &[String]) -> StorageResult<RowHandle> { unreachable!() }
    fn update(&self, _: &str, _: Values, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
}

#[test]
fn an_unreadable_first_commit_is_not_none() {
    for (label, cell, expected) in [
        ("no row", None, None),
        ("text", Some(TypedValue::Text("c3".into())), Some(Ok("c3".to_string()))),
        ("blob", Some(TypedValue::Blob(vec![0xff])), Some(Err("its first commit cannot be read".to_string()))),
        ("null", Some(TypedValue::Null), Some(Err("it has no first commit".to_string()))),
    ] {
        assert_eq!(recorded_first_commit(&Identity(cell)).unwrap(), expected, "{label}");
    }
}
