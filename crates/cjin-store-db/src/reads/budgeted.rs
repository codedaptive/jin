use ccsrv_db::persistence_kit::{
    OrderClause, RowHandle, RowStore, StorageError, StoragePredicate, StorageResult, StorageRow, TypedValue,
};
use cjin_store::Deadline;
use std::collections::BTreeMap;
use std::time::Instant;

type Values = BTreeMap<String, TypedValue>;

pub(super) struct Budgeted<'a> {
    pub(super) store: &'a dyn RowStore,
    pub(super) deadline: &'a Deadline,
    pub(super) call: &'a str,
    pub(super) since: Instant,
    pub(super) missed: &'a std::sync::OnceLock<cjin_store::Unusable>,
}

impl Budgeted<'_> {
    fn check(&self) -> StorageResult<()> {
        self.deadline.check(self.call, self.since, Instant::now())
            .map_err(|e| StorageError::BackendError { underlying: self.missed.get_or_init(|| e).to_string() })
    }
}

impl RowStore for Budgeted<'_> {
    fn insert(&self, table: &str, values: Values) -> StorageResult<RowHandle> {
        self.store.insert(table, values)
    }

    fn upsert(&self, table: &str, values: Values, keys: &[String]) -> StorageResult<RowHandle> {
        self.store.upsert(table, values, keys)
    }

    fn update(&self, table: &str, values: Values, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.store.update(table, values, predicate)
    }

    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.store.delete(table, predicate)
    }

    fn insert_sync(&self, table: &str, values: Values) -> StorageResult<RowHandle> {
        self.store.insert_sync(table, values)
    }

    fn upsert_sync(&self, table: &str, values: Values, keys: &[String]) -> StorageResult<RowHandle> {
        self.store.upsert_sync(table, values, keys)
    }

    fn delete_sync(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.store.delete_sync(table, predicate)
    }

    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
        self.check()?;
        self.store.count(table, predicate)
    }

    fn query(
        &self, table: &str, predicate: Option<&StoragePredicate>, order: &[OrderClause],
        limit: Option<usize>, offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        self.check()?;
        self.store.query(table, predicate, order, limit, offset)
    }

    fn query_projected(
        &self, table: &str, columns: &[&str], predicate: Option<&StoragePredicate>, order: &[OrderClause],
        limit: Option<usize>, offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        self.check()?;
        self.store.query_projected(table, columns, predicate, order, limit, offset)
    }

    fn query_skip_corrupt(
        &self, table: &str, predicate: Option<&StoragePredicate>, order: &[OrderClause],
        limit: Option<usize>, offset: Option<usize>,
    ) -> StorageResult<(Vec<StorageRow>, usize)> {
        self.check()?;
        self.store.query_skip_corrupt(table, predicate, order, limit, offset)
    }

    fn query_projected_skip_corrupt(
        &self, table: &str, columns: &[&str], predicate: Option<&StoragePredicate>, order: &[OrderClause],
        limit: Option<usize>, offset: Option<usize>,
    ) -> StorageResult<(Vec<StorageRow>, usize)> {
        self.check()?;
        self.store.query_projected_skip_corrupt(table, columns, predicate, order, limit, offset)
    }
}

#[cfg(test)]
#[path = "budgeted_tests.rs"]
mod tests;
