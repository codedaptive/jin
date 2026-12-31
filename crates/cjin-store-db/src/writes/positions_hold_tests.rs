// codechi:test zut
use super::positions_hold;
use crate::support::predicates::{values, Values};
use ccsrv_db::persistence_kit::{OrderClause, RowHandle, RowStore, StoragePredicate, StorageResult, StorageRow, TypedValue};
use cjin_rows::{Row, WT};
use std::collections::HashMap;

struct InputRows(Option<Values>);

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
fn reused_positions_must_still_hold_their_rows() {
    let positions = HashMap::from([(Row::new(WT, "a.rs", "original"), 1)]);
    let sets = HashMap::from([("digest".into(), vec![1])]);
    let mut failures = Vec::new();
    for (hash, expected) in [(Some("original"), true), (None, false), (Some("replacement"), false)] {
        let row = hash.map(|hash| values(&[("kind", WT), ("name", "a.rs"), ("hash", hash)], &[("position", 1)]));
        let actual = positions_hold(&InputRows(row), 2, &positions, &sets).unwrap();
        if actual != expected { failures.push(format!("{hash:?}: got {actual}, expected {expected}")); }
    }
    for column in ["kind", "name", "hash", "position"] {
        let mut cases = vec![None, Some(if column == "position" { TypedValue::Text("wrong".into()) } else { TypedValue::Int(7) }), Some(TypedValue::Null)];
        if column == "position" { cases.push(Some(TypedValue::Timestamp(0))); }
        for value in cases {
            let mut row = values(&[("kind", ""), ("name", ""), ("hash", "")], &[("position", 0)]);
            row.remove(column);
            if let Some(value) = &value { row.insert(column.into(), value.clone()); }
            let positions = HashMap::from([(Row::new("", "", ""), 0)]);
            let sets = HashMap::from([("digest".into(), vec![0])]);
            let actual = positions_hold(&InputRows(Some(row)), 1, &positions, &sets).unwrap();
            if actual { failures.push(format!("{column} {value:?}: got true, expected false")); }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
