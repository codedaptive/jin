// codechi:test zut
use super::{now_ms, RowStore, StoragePredicate};
use crate::predicates::{eq, values, Values};
use ccsrv_db::persistence_kit::{OrderClause, RowHandle, StorageResult, StorageRow};

struct Rows(Vec<i64>);

impl RowStore for Rows {
    fn query(
        &self, _: &str, _: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        Ok(self.0.iter().map(|&time| StorageRow::new(values(&[], &[("time", time)]))).collect())
    }

    fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> {
        unreachable!()
    }

    fn insert(&self, _: &str, _: Values) -> StorageResult<RowHandle> {
        unreachable!()
    }

    fn upsert(&self, _: &str, _: Values, _: &[String]) -> StorageResult<RowHandle> {
        unreachable!()
    }

    fn update(&self, _: &str, _: Values, _: &StoragePredicate) -> StorageResult<usize> {
        unreachable!()
    }

    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> {
        unreachable!()
    }
}

#[test]
fn later_time() {
    let which = eq("inventory", "source", "src");
    for (name, times, expected) in [
        ("no rows", vec![], None),
        ("future", vec![9_000_000_000_000], Some(9_000_000_000_001)),
        ("several", vec![1, 9_000_000_000_004, 9_000_000_000_001], Some(9_000_000_000_005)),
        ("past", vec![1], None),
    ] {
        let before = now_ms();
        let time = super::later_time(&Rows(times), "inventory", Some(&which)).unwrap();
        match expected {
            Some(stamp) => assert_eq!(time, stamp, "{name}"),
            None => assert!((before..=now_ms()).contains(&time), "{name}: {time}"),
        }
    }
}
