// codechi:test zut
use super::*;
use ccsrv_db::persistence_kit::{Column, RowKey, StorageError, TypedValue};

struct Rows(Option<usize>);

impl Rows {
    fn rows(&self) -> StorageResult<usize> {
        self.0.ok_or(StorageError::BackendError { underlying: "refused".into() })
    }

    fn row(&self) -> StorageResult<RowHandle> {
        self.rows().map(|_| RowHandle::new("t", RowKey::nil()))
    }
}

impl RowStore for Rows {
    fn insert(&self, _: &str, _: Values) -> StorageResult<RowHandle> { self.row() }
    fn upsert(&self, _: &str, _: Values, _: &[String]) -> StorageResult<RowHandle> { self.row() }
    fn update(&self, _: &str, _: Values, _: &StoragePredicate) -> StorageResult<usize> { self.rows() }
    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> { self.rows() }
    fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> { self.rows() }
    fn query(
        &self, _: &str, _: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        self.rows().map(|_| vec![])
    }
}

type Op = fn(&dyn RowStore, &StoragePredicate) -> bool;

#[test]
fn counts_only_the_rows_a_successful_write_changed() {
    let which = StoragePredicate::Eq(Column::new("t", "id"), TypedValue::Int(1));
    let ops: [(&str, Op, usize, usize); 9] = [
        ("insert", |s, _| s.insert("t", Values::new()).is_ok(), 1, 1),
        ("upsert", |s, _| s.upsert("t", Values::new(), &[]).is_ok(), 1, 1),
        ("insert_sync", |s, _| s.insert_sync("t", Values::new()).is_ok(), 1, 1),
        ("upsert_sync", |s, _| s.upsert_sync("t", Values::new(), &[]).is_ok(), 1, 1),
        ("update", |s, w| s.update("t", Values::new(), w).is_ok(), 0, 3),
        ("delete", |s, w| s.delete("t", w).is_ok(), 0, 3),
        ("delete_sync", |s, w| s.delete_sync("t", w).is_ok(), 0, 3),
        ("count", |s, w| s.count("t", Some(w)).is_ok(), 0, 0),
        ("query", |s, w| s.query("t", Some(w), &[], None, None).is_ok(), 0, 0),
    ];
    for (name, op, matching_none, matching_three) in ops {
        for (matched, expected) in [(None, 0), (Some(0), matching_none), (Some(3), matching_three)] {
            let rows = Rows(matched);
            let counting = CountingStore { store: &rows, changed: AtomicUsize::new(0) };
            assert_eq!(op(&counting, &which), matched.is_some(), "{name} {matched:?}");
            assert_eq!(counting.changed.into_inner(), expected, "{name} {matched:?}");
        }
    }
}
