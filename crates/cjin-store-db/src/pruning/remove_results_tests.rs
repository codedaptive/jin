// codechi:test zut
use super::{remove_results, RowStore, StoragePredicate, StoredResult, Tally};
use crate::support::predicates::{values, Values};
use ccsrv_db::persistence_kit::{OrderClause, RowHandle, StorageResult, StorageRow, TypedValue};
use cjin_store::RecordTime;
use std::sync::Mutex;

struct Rows(Mutex<Vec<(String, Values)>>);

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
        Ok(self.0.lock().unwrap().iter().filter(|(name, row)| name == table && which.is_none_or(|p| matches(row, p)))
            .map(|(_, row)| StorageRow::new(row.clone())).collect())
    }

    fn delete(&self, table: &str, which: &StoragePredicate) -> StorageResult<usize> {
        let mut rows = self.0.lock().unwrap();
        let before = rows.len();
        rows.retain(|(name, row)| name != table || !matches(row, which));
        Ok(before - rows.len())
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
    for (label, results, removed, damaged, expected_holds) in [
        ("nothing", vec![&a, &b], vec![], false, vec![21, 22, 23, 24, 25]),
        ("one of two", vec![&a, &b], vec![1], false, vec![22, 23, 24]),
        ("both", vec![&a, &b], vec![1, 2], false, vec![22, 24]),
        ("an id that is not text", vec![&a, &blob], vec![3], false, vec![21, 22, 23, 24, 25]),
        ("an empty text id", vec![&a, &empty], vec![4], false, vec![21, 22, 23, 25]),
        ("an empty text id beside a kept unreadable one", vec![&blob, &empty], vec![4], false, vec![21, 22, 23, 24, 25]),
        ("unreadable gone hold serial", vec![&a, &b], vec![1], true, vec![0, 22, 24]),
    ] {
        let mut entries: Vec<(String, Values)> = ["observations", "outputs"].into_iter()
            .flat_map(|table| (1..=4).map(move |serial| (table.into(), values(&[], &[("serial", serial)]))))
            .collect();
        let holds = if damaged {
            vec![("result", "a", TypedValue::Text("bad".into())), ("result", "b", TypedValue::Int(0)),
                ("receipt", "a", TypedValue::Int(22)), ("result", "", TypedValue::Int(24))]
        } else {
            [("result", "a", 21), ("receipt", "a", 22), ("result", "b", 23), ("result", "", 24), ("result", "a", 25)]
                .into_iter().map(|(what, id, serial)| (what, id, TypedValue::Int(serial))).collect()
        };
        entries.extend(holds.into_iter().map(|(what, id, serial)| {
            let mut row = values(&[("what", what), ("id", id)], &[]);
            row.insert("serial".into(), serial);
            ("holds".into(), row)
        }));
        let rows = Rows(Mutex::new(entries));
        let mut tally = Tally::default();
        let count = removed.len() as u64;
        let results: Vec<_> = results.into_iter().cloned().collect();
        let text_ids = results.iter().map(|result| result.serial).filter(|&serial| serial != BLOB).collect();
        remove_results(&rows, &results, &text_ids, &removed.iter().copied().collect(), &mut tally).unwrap();
        let entries = rows.0.into_inner().unwrap();
        let mut actual: Vec<_> = entries.iter().filter(|(table, _)| table == "holds").map(|(_, row)| row["serial"].clone()).collect();
        let mut expected: Vec<_> = expected_holds.into_iter().map(TypedValue::Int).collect();
        actual.sort_by_key(|value| format!("{value:?}"));
        expected.sort_by_key(|value| format!("{value:?}"));
        assert_eq!(actual, expected, "{label}: holds");
        for table in ["observations", "outputs"] {
            let serials: Vec<_> = entries.iter().filter(|(name, _)| name == table).map(|(_, row)| row["serial"].clone()).collect();
            let expected: Vec<_> = (1..=4).filter(|serial| !removed.contains(serial)).map(TypedValue::Int).collect();
            assert_eq!(serials, expected, "{label}: {table}");
        }
        assert_eq!((tally.results, tally.outputs, tally.receipts), (count, count, 0), "{label}");
    }
}
