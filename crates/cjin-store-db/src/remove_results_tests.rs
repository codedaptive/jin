// codechi:test zut
use super::{remove_results, RowStore, StoragePredicate, StoredResult, Tally};
use crate::predicates::{values, Values};
use ccsrv_db::persistence_kit::{OrderClause, RowHandle, StorageResult, StorageRow, TypedValue};
use cjin_store::RecordTime;
use std::sync::Mutex;

#[derive(Default)]
struct Rows(Mutex<Vec<(String, Vec<i64>)>>);

fn matches(row: &Values, which: &StoragePredicate) -> bool {
    match which {
        StoragePredicate::And(all) => all.iter().all(|one| matches(row, one)),
        StoragePredicate::Eq(column, value) => row.get(&column.name) == Some(value),
        StoragePredicate::In(column, among) => row.get(&column.name).is_some_and(|value| among.contains(value)),
        other => panic!("the stand-in does not take {other:?}"),
    }
}

impl RowStore for Rows {
    fn query(
        &self, table: &str, which: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        assert_eq!(table, "holds");
        Ok([("result", "a", 21), ("receipt", "a", 22), ("result", "b", 23), ("result", "", 24), ("result", "a", 25)]
            .into_iter().map(|(what, id, serial)| values(&[("what", what), ("id", id)], &[("serial", serial)]))
            .filter(|row| which.is_none_or(|which| matches(row, which))).map(StorageRow::new).collect())
    }

    fn delete(&self, table: &str, which: &StoragePredicate) -> StorageResult<usize> {
        let StoragePredicate::In(column, among) = which else { panic!("{which:?}") };
        assert_eq!(column.name, "serial");
        let serials: Vec<_> = among.iter().map(|value| match value {
            TypedValue::Int(serial) => *serial,
            other => panic!("{other:?}"),
        }).collect();
        let deleted = serials.len();
        self.0.lock().unwrap().push((table.into(), serials));
        Ok(deleted)
    }

    fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> { unreachable!() }
    fn insert(&self, _: &str, _: Values) -> StorageResult<RowHandle> { unreachable!() }
    fn upsert(&self, _: &str, _: Values, _: &[String]) -> StorageResult<RowHandle> { unreachable!() }
    fn update(&self, _: &str, _: Values, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
}

#[test]
fn deletes_the_given_serials_and_the_holds_of_their_text_ids() {
    const BLOB: i64 = 3;
    let result = |serial, id: &str| StoredResult {
        serial, id: id.into(), key: "k".into(), outcome: "pass".into(), forgotten: false, made: None,
        time: RecordTime::At(serial), unread: None,
    };
    let (a, b, blob, empty) = (result(1, "a"), result(2, "b"), result(BLOB, ""), result(4, ""));
    for (label, results, removed, expected) in [
        ("nothing", vec![&a, &b], vec![], vec![]),
        ("one of two", vec![&a, &b], vec![1], vec![("observations", vec![1]), ("outputs", vec![1]), ("holds", vec![21, 25])]),
        ("both", vec![&a, &b], vec![1, 2],
            vec![("observations", vec![1, 2]), ("outputs", vec![1, 2]), ("holds", vec![21, 23, 25])]),
        ("an id that is not text", vec![&a, &blob], vec![3], vec![("observations", vec![3]), ("outputs", vec![3])]),
        ("an empty text id", vec![&a, &empty], vec![4], vec![("observations", vec![4]), ("outputs", vec![4]), ("holds", vec![24])]),
        ("an empty text id beside a kept unreadable one", vec![&blob, &empty], vec![4],
            vec![("observations", vec![4]), ("outputs", vec![4])]),
    ] {
        let rows = Rows::default();
        let mut tally = Tally::default();
        let count = removed.len() as u64;
        let results: Vec<_> = results.into_iter().cloned().collect();
        let text_ids = results.iter().map(|result| result.serial).filter(|&serial| serial != BLOB).collect();
        remove_results(&rows, &results, &text_ids, &removed.into_iter().collect(), &mut tally).unwrap();
        let expected: Vec<_> = expected.into_iter().map(|(table, serials)| (String::from(table), serials)).collect();
        assert_eq!(rows.0.into_inner().unwrap(), expected, "{label}");
        assert_eq!((tally.results, tally.outputs, tally.receipts), (count, count, 0), "{label}");
    }
}
