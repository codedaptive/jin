use super::missing_positions;
use crate::support::predicates::Values;
use ccsrv_db::persistence_kit::{OrderClause, RowHandle, RowStore, StoragePredicate, StorageResult, StorageRow, TypedValue::Int};
use std::collections::HashSet;

struct InputRows(Vec<StorageRow>);

impl RowStore for InputRows {
    fn count(&self, table: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> {
        assert_eq!(table, "input_rows");
        Ok(self.0.len())
    }

    fn query(
        &self, table: &str, _: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        assert_eq!(table, "input_rows");
        Ok(self.0.clone())
    }

    fn insert(&self, _: &str, _: Values) -> StorageResult<RowHandle> { unreachable!() }
    fn upsert(&self, _: &str, _: Values, _: &[String]) -> StorageResult<RowHandle> { unreachable!() }
    fn update(&self, _: &str, _: Values, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
}

#[test]
fn missing_positions_reports_only_listed_positions_without_rows() {
    let rows = InputRows(vec![
        StorageRow::from_pairs([("position", Int(3))]),
        StorageRow::from_pairs([("position", Int(7))]),
    ]);
    for (case, positions, expected) in [
        ("all present", HashSet::from([3, 7]), HashSet::new()),
        ("some absent", HashSet::from([3, 4, 7, 9]), HashSet::from([4, 9])),
        ("above i64::MAX", HashSet::from([3, 7, usize::MAX]), HashSet::from([usize::MAX])),
    ] {
        assert_eq!(missing_positions(&rows, positions).unwrap(), expected, "{case}");
    }
}
