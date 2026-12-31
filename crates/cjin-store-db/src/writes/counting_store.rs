use crate::support::predicates::Values;
use ccsrv_db::persistence_kit::{
    Column, OrderClause, RowHandle, RowStore, StoragePredicate, StorageResult, StorageRow,
};
use std::sync::atomic::{AtomicUsize, Ordering};

pub(super) struct CountingStore<'a> {
    pub(super) store: &'a dyn RowStore,
    pub(super) changed: AtomicUsize,
}

fn counted<T>(changed: &AtomicUsize, saved: StorageResult<T>, rows: impl FnOnce(&T) -> usize) -> StorageResult<T> {
    saved.inspect(|out| { changed.fetch_add(rows(out), Ordering::Relaxed); })
}

fn stored(store: &dyn RowStore, table: &str, values: &Values, which: &StoragePredicate) -> StorageResult<Vec<StorageRow>> {
    let columns: Vec<&str> = values.keys().map(String::as_str).collect();
    store.query_projected(table, &columns, Some(which), &[], None, None)
}

fn holds(row: &StorageRow, values: &Values) -> bool {
    values.iter().all(|(column, value)| row.get(column) == Some(value))
}

fn upsert_changes(store: &dyn RowStore, table: &str, values: &Values, keys: &[String]) -> usize {
    let key = |name: &String| Some(StoragePredicate::Eq(Column::new(table, name), values.get(name)?.clone()));
    let which = keys.iter().map(key).collect::<Option<Vec<_>>>().filter(|which| !which.is_empty());
    let rows = which.and_then(|which| stored(store, table, values, &StoragePredicate::And(which)).ok());
    usize::from(!rows.is_some_and(|rows| rows.first().is_some_and(|row| holds(row, values))))
}

impl RowStore for CountingStore<'_> {
    fn insert(&self, table: &str, values: Values) -> StorageResult<RowHandle> {
        counted(&self.changed, self.store.insert(table, values), |_| 1)
    }

    fn upsert(&self, table: &str, values: Values, keys: &[String]) -> StorageResult<RowHandle> {
        let changes = upsert_changes(self.store, table, &values, keys);
        counted(&self.changed, self.store.upsert(table, values, keys), |_| changes)
    }

    fn update(&self, table: &str, values: Values, predicate: &StoragePredicate) -> StorageResult<usize> {
        let changes = stored(self.store, table, &values, predicate)
            .map(|rows| rows.iter().filter(|row| !holds(row, &values)).count()).ok();
        counted(&self.changed, self.store.update(table, values, predicate), |matched| changes.unwrap_or(*matched))
    }

    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        counted(&self.changed, self.store.delete(table, predicate), |rows| *rows)
    }

    fn insert_sync(&self, table: &str, values: Values) -> StorageResult<RowHandle> {
        counted(&self.changed, self.store.insert_sync(table, values), |_| 1)
    }

    fn upsert_sync(&self, table: &str, values: Values, keys: &[String]) -> StorageResult<RowHandle> {
        let changes = upsert_changes(self.store, table, &values, keys);
        counted(&self.changed, self.store.upsert_sync(table, values, keys), |_| changes)
    }

    fn delete_sync(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        counted(&self.changed, self.store.delete_sync(table, predicate), |rows| *rows)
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
