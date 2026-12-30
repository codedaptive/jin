// codechi:test zut
use super::held_keys;
use crate::support::predicates::{values, Values};
use ccsrv_db::persistence_kit::{OrderClause, RowHandle, RowStore, StoragePredicate, StorageResult, StorageRow, TypedValue};
use std::collections::BTreeSet;

struct Registrations(Vec<Values>);

impl RowStore for Registrations {
    fn query(
        &self, table: &str, which: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        assert_eq!(table, "registrations");
        let Some(StoragePredicate::Eq(column, value)) = which else { panic!("unexpected predicate: {which:?}") };
        Ok(self.0.iter().filter(|row| row.get(&column.name) == Some(value)).map(|row| StorageRow::new(row.clone())).collect())
    }

    fn count(&self, table: &str, which: Option<&StoragePredicate>) -> StorageResult<usize> {
        Ok(self.query(table, which, &[], None, None)?.len())
    }

    fn insert(&self, _: &str, _: Values) -> StorageResult<RowHandle> { unreachable!() }
    fn upsert(&self, _: &str, _: Values, _: &[String]) -> StorageResult<RowHandle> { unreachable!() }
    fn update(&self, _: &str, _: Values, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
}

fn registration(test: &str, key: &str) -> Values {
    values(&[("test", test), ("key", key)], &[])
}

#[test]
fn a_readable_key_stands_and_an_unreadable_test_key_means_every_registered_key() {
    let mut unreadable = registration("t", "");
    unreadable.insert("key".into(), TypedValue::Blob(vec![0xff]));
    let store = Registrations(vec![
        registration("t", "first"), registration("t", "second"), unreadable, registration("other", "third"),
    ]);
    let cases: [(&str, &str, Option<&str>, &[&str]); 5] = [
        ("test", "t", Some("linked"), &["linked"]),
        ("group", "t", Some("linked"), &["linked"]),
        ("test", "t", None, &["first", "second"]),
        ("test", "unregistered", None, &[]),
        ("group", "t", None, &[]),
    ];
    for (scope, owner, key, expected) in cases {
        let expected: BTreeSet<String> = expected.iter().map(|&key| key.into()).collect();
        assert_eq!(held_keys(&store, scope, owner, key.map(str::to_string)).unwrap(), expected, "{scope} {owner} {key:?}");
    }
}
