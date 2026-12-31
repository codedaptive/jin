// codechi:test zut
use super::RowStore;
use crate::support::predicates::{values, Values};
use ccsrv_db::persistence_kit::{OrderClause, RowHandle, StoragePredicate, StorageResult, StorageRow};
use cjin_store::now_ms;

struct Rows(Vec<Values>);

impl RowStore for Rows {
    fn query(
        &self, _: &str, _: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        Ok(self.0.iter().cloned().map(StorageRow::new).collect())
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
fn damaged_record_gets_no_replacement_time() {
    let listing = values(&[("source", "py:a"), ("key", "bad"), ("time", "unknown")], &[]);
    let mut unread = vec![];
    let time = super::later_time(&Rows(vec![listing]), "py:a", "bad", &mut unread).unwrap();
    assert_eq!(time, None);
    assert_eq!(unread.len(), 1);
    assert_eq!(unread[0].unread.name, "the py listing of a");
    assert_eq!(unread[0].unread.kind, cjin_store::UnreadKind::StoredRecord {
        meaning: "it is missing, so its root is listed again.",
    });
}

#[test]
fn later_time() {
    for (name, times, expected) in [
        ("no rows", vec![], None),
        ("future", vec![9_000_000_000_000], Some(9_000_000_000_001)),
        ("several", vec![1, 9_000_000_000_004, 9_000_000_000_001], Some(9_000_000_000_005)),
        ("past", vec![1], None),
    ] {
        let rows = Rows(times.into_iter().map(|time| values(&[("source", "src")], &[("time", time)])).collect());
        let before = now_ms();
        let time = super::later_time(&rows, "src", "next", &mut vec![]).unwrap().unwrap();
        match expected {
            Some(stamp) => assert_eq!(time, stamp, "{name}"),
            None => assert!((before..=now_ms()).contains(&time), "{name}: {time}"),
        }
    }
}
