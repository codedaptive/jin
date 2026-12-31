// codechi:test zut
use super::observation_rows;
use crate::support::predicates::{values, Values};
use ccsrv_db::persistence_kit::{OrderClause, RowHandle, RowStore, StoragePredicate, StorageResult, StorageRow, TypedValue::Text};
use ccsrv_db::text_of;

struct Observations;

impl RowStore for Observations {
    fn query(
        &self, table: &str, which: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        assert_eq!(table, "observations");
        let Some(StoragePredicate::In(_, tests)) = which else { panic!() };
        assert_eq!(tests, &[Text("a".into()), Text("b".into()), Text("c".into())]);
        Ok([("a", "1"), ("b", "2"), ("a", "3")].into_iter().map(|(test, id)| {
            StorageRow::new(values(&[("test", test), ("id", id), ("key", "k")], &[("time", 1), ("forgotten", 0)]))
        }).collect())
    }

    fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> { unreachable!() }
    fn insert(&self, _: &str, _: Values) -> StorageResult<RowHandle> { unreachable!() }
    fn upsert(&self, _: &str, _: Values, _: &[String]) -> StorageResult<RowHandle> { unreachable!() }
    fn update(&self, _: &str, _: Values, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
}

#[test]
fn groups_only_tests_with_observations() {
    let groups = observation_rows(&Observations, &["a", "b", "c"]).unwrap();
    for (test, expected) in [("a", Some(vec!["1", "3"])), ("b", Some(vec!["2"])), ("c", None)] {
        let ids = groups.get(test).map(|rows| rows.iter().map(|row| text_of(row, "id")).collect::<Vec<_>>());
        assert_eq!(ids, expected.map(|ids| ids.into_iter().map(String::from).collect()), "{test}");
    }
}
