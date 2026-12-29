use super::positions_of;
use crate::support::predicates::{values, Values};
use ccsrv_db::persistence_kit::{OrderClause, RowHandle, RowStore, StoragePredicate, StorageResult, StorageRow, TypedValue};
use cjin_rows::{Row, WT};
use std::collections::HashMap;

struct InputRows(Vec<Values>);

impl RowStore for InputRows {
    fn query(
        &self, table: &str, _: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        assert_eq!(table, "input_rows");
        Ok(self.0.iter().cloned().map(StorageRow::new).collect())
    }

    fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> { unreachable!() }
    fn insert(&self, _: &str, _: Values) -> StorageResult<RowHandle> { unreachable!() }
    fn upsert(&self, _: &str, _: Values, _: &[String]) -> StorageResult<RowHandle> { unreachable!() }
    fn update(&self, _: &str, _: Values, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
}

#[test]
fn positions_of_passes_over_unreadable_rows() {
    use TypedValue::{Int, Null, Text, Timestamp};
    let mut rows = vec![values(&[("kind", WT), ("name", "a.rs"), ("hash", "h")], &[("position", 1)])];
    let mut wanted = vec![Row::new(WT, "a.rs", "h")];
    for (name, position) in [
        ("b.rs", Some(Text("wrong".into()))),
        ("c.rs", Some(Null)),
        ("d.rs", None),
        ("e.rs", Some(Timestamp(3))),
        ("f.rs", Some(Int(-1))),
    ] {
        let mut row = values(&[("kind", WT), ("name", name), ("hash", "h")], &[]);
        if let Some(value) = position { row.insert("position".into(), value); }
        rows.push(row);
        wanted.push(Row::new(WT, name, "h"));
    }
    let mut row = values(&[("kind", WT), ("name", "g.rs")], &[("position", 2)]);
    row.insert("hash".into(), Int(7));
    rows.push(row);
    wanted.push(Row::new(WT, "g.rs", ""));
    let actual = positions_of(&InputRows(rows), &wanted.iter().collect::<Vec<_>>()).unwrap();
    assert_eq!(actual, HashMap::from([(Row::new(WT, "a.rs", "h"), 1)]));
}
