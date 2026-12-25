use super::predicates::Values;
use ccsrv_db::persistence_kit::{OrderClause, RowHandle, RowStore, StoragePredicate, StorageResult, StorageRow};
use std::sync::atomic::{AtomicUsize, Ordering};

pub(super) struct CountingStore<'a> {
    pub(super) store: &'a dyn RowStore,
    pub(super) changed: AtomicUsize,
}

impl CountingStore<'_> {
    fn one(&self, saved: StorageResult<RowHandle>) -> StorageResult<RowHandle> {
        saved.inspect(|_| { self.changed.fetch_add(1, Ordering::Relaxed); })
    }

    fn rows(&self, changed: StorageResult<usize>) -> StorageResult<usize> {
        changed.inspect(|rows| { self.changed.fetch_add(*rows, Ordering::Relaxed); })
    }
}

impl RowStore for CountingStore<'_> {
    fn insert(&self, table: &str, values: Values) -> StorageResult<RowHandle> {
        self.one(self.store.insert(table, values))
    }

    fn upsert(&self, table: &str, values: Values, keys: &[String]) -> StorageResult<RowHandle> {
        self.one(self.store.upsert(table, values, keys))
    }

    fn update(&self, table: &str, values: Values, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.rows(self.store.update(table, values, predicate))
    }

    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.rows(self.store.delete(table, predicate))
    }

    fn insert_sync(&self, table: &str, values: Values) -> StorageResult<RowHandle> {
        self.one(self.store.insert_sync(table, values))
    }

    fn upsert_sync(&self, table: &str, values: Values, keys: &[String]) -> StorageResult<RowHandle> {
        self.one(self.store.upsert_sync(table, values, keys))
    }

    fn delete_sync(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.rows(self.store.delete_sync(table, predicate))
    }

    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
        self.store.count(table, predicate)
    }

    fn query(
        &self, table: &str, predicate: Option<&StoragePredicate>, order: &[OrderClause],
        limit: Option<usize>, offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        self.store.query(table, predicate, order, limit, offset)
    }

    fn query_projected(
        &self, table: &str, columns: &[&str], predicate: Option<&StoragePredicate>, order: &[OrderClause],
        limit: Option<usize>, offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        self.store.query_projected(table, columns, predicate, order, limit, offset)
    }

    fn query_skip_corrupt(
        &self, table: &str, predicate: Option<&StoragePredicate>, order: &[OrderClause],
        limit: Option<usize>, offset: Option<usize>,
    ) -> StorageResult<(Vec<StorageRow>, usize)> {
        self.store.query_skip_corrupt(table, predicate, order, limit, offset)
    }

    fn query_projected_skip_corrupt(
        &self, table: &str, columns: &[&str], predicate: Option<&StoragePredicate>, order: &[OrderClause],
        limit: Option<usize>, offset: Option<usize>,
    ) -> StorageResult<(Vec<StorageRow>, usize)> {
        self.store.query_projected_skip_corrupt(table, columns, predicate, order, limit, offset)
    }
}

#[cfg(test)]
#[path = "counting_store_tests.rs"]
mod tests;
