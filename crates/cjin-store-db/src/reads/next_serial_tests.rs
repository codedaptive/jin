// codechi:test zut
use super::{next_serial, OrderClause, RowStore};
use crate::support::predicates::{values, Values};
use ccsrv_db::persistence_kit::{OrderDirection, RowHandle, StoragePredicate, StorageResult, StorageRow};
use ccsrv_db::int_of;

struct Serials(&'static [(&'static str, &'static [i64])]);

impl RowStore for Serials {
    fn query(
        &self, table: &str, _: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        let mut rows: Vec<_> = self.0.iter().filter(|(name, _)| *name == table).flat_map(|(_, serials)| *serials)
            .map(|&serial| StorageRow::new(values(&[], &[("serial", serial)]))).collect();
        for clause in order {
            rows.sort_by_key(|row| int_of(row, &clause.column.name));
            if matches!(clause.direction, OrderDirection::Descending) {
                rows.reverse();
            }
        }
        rows.truncate(limit.unwrap_or(usize::MAX));
        Ok(rows)
    }

    fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> { unreachable!() }
    fn insert(&self, _: &str, _: Values) -> StorageResult<RowHandle> { unreachable!() }
    fn upsert(&self, _: &str, _: Values, _: &[String]) -> StorageResult<RowHandle> { unreachable!() }
    fn update(&self, _: &str, _: Values, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
}

#[test]
fn one_more_than_the_highest_serial_of_the_listed_tables() {
    let full = Serials(&[("observations", &[3, 9, 4]), ("outputs", &[2, 11, 5]), ("holds", &[50])]);
    for (label, store, tables, expected) in [
        ("empty tables", &Serials(&[]), &["observations", "outputs"][..], 1),
        ("one table", &full, &["observations"], 10),
        ("highest in the second", &full, &["observations", "outputs"], 12),
        ("highest in the first", &full, &["outputs", "observations"], 12),
        ("one listed table empty", &full, &["observations", "absent"], 10),
    ] {
        assert_eq!(next_serial(store, tables, &mut Vec::new()).unwrap(), expected, "{label}");
    }
}
