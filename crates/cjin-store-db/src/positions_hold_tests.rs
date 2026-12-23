// codechi:test zut
use super::positions_hold;
use crate::predicates::{values, Values};
use ccsrv_db::persistence_kit::{OrderClause, RowHandle, RowStore, StoragePredicate, StorageResult, StorageRow};
use cjin_rows::{Row, WT};
use std::collections::HashMap;

struct InputRows(Option<&'static str>);

impl RowStore for InputRows {
    fn query(
        &self, table: &str, _: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        assert_eq!(table, "input_rows");
        Ok(self.0.into_iter().map(|hash| StorageRow::new(values(
            &[("kind", WT), ("name", "a.rs"), ("hash", hash)], &[("position", 1)],
        ))).collect())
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
    for (hash, expected) in [(Some("original"), true), (None, false), (Some("replacement"), false)] {
        assert_eq!(positions_hold(&InputRows(hash), 2, &positions, &sets).unwrap(), expected, "{hash:?}");
    }
}
