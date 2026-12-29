// codechi:test zut
use super::output_rows;
use crate::support::predicates::Values;
use ccsrv_db::persistence_kit::{
    OrderClause, RowHandle, RowStore, StoragePredicate, StorageResult, StorageRow,
    TypedValue::{Blob, Int, Null, Text},
};

struct Outputs;

impl RowStore for Outputs {
    fn query(
        &self, table: &str, which: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        assert_eq!(table, "outputs");
        let Some(StoragePredicate::In(column, serials)) = which else { panic!() };
        assert_eq!(column.name, "serial");
        assert_eq!(serials, &[Int(0), Int(7)]);
        Ok([Int(0), Int(7), Text("0".into()), Blob(vec![0]), Null]
            .map(|serial| StorageRow::from_pairs([("serial", serial)])).into())
    }

    fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> { unreachable!() }
    fn insert(&self, _: &str, _: Values) -> StorageResult<RowHandle> { unreachable!() }
    fn upsert(&self, _: &str, _: Values, _: &[String]) -> StorageResult<RowHandle> { unreachable!() }
    fn update(&self, _: &str, _: Values, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
}

#[test]
fn queries_and_indexes_only_integer_serials() {
    let rows = [Text("0".into()), Blob(vec![0]), Null, Int(0), Int(7)]
        .map(|serial| StorageRow::from_pairs([("serial", serial)]));
    assert!(output_rows(&Outputs, &rows[..3]).unwrap().is_empty());
    let outputs = output_rows(&Outputs, &rows).unwrap();
    assert_eq!(outputs.len(), 2);
    assert_eq!(outputs[&0].get("serial"), Some(&Int(0)));
    assert_eq!(outputs[&7].get("serial"), Some(&Int(7)));
}
