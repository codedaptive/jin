// codechi:test zut
use crate::support::predicates::{eq, keys, values};
use super::*;
use ccsrv_db::persistence_kit::{RowKey, StorageError, TypedValue};
use std::sync::Mutex;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Refuse {
    Nothing,
    Reads,
    Writes,
}

struct Rows {
    rows: Mutex<Vec<Values>>,
    refuse: Refuse,
    coerce_note: bool,
}

fn matches(row: &Values, which: &StoragePredicate) -> bool {
    match which {
        StoragePredicate::And(all) => all.iter().all(|one| matches(row, one)),
        StoragePredicate::Eq(column, value) => row.get(&column.name) == Some(value),
        other => panic!("the stand-in does not take {other:?}"),
    }
}

impl Rows {
    fn access<T>(&self, refused: Refuse, run: impl FnOnce(&mut Vec<Values>) -> T) -> StorageResult<T> {
        if self.refuse == refused {
            return Err(StorageError::BackendError { underlying: "refused".into() });
        }
        Ok(run(&mut self.rows.lock().unwrap()))
    }
}

impl RowStore for Rows {
    fn insert(&self, _: &str, row: Values) -> StorageResult<RowHandle> {
        self.access(Refuse::Writes, |rows| rows.push(row)).map(|_| RowHandle::new("t", RowKey::nil()))
    }
    fn upsert(&self, _: &str, row: Values, keys: &[String]) -> StorageResult<RowHandle> {
        self.access(Refuse::Writes, |rows| {
            rows.retain(|old| keys.is_empty() || keys.iter().any(|key| old.get(key) != row.get(key)));
            rows.push(row);
        }).map(|_| RowHandle::new("t", RowKey::nil()))
    }
    fn update(&self, _: &str, new: Values, which: &StoragePredicate) -> StorageResult<usize> {
        self.access(Refuse::Writes, |rows| {
            rows.iter_mut().filter(|row| matches(row, which)).map(|row| row.extend(new.clone())).count()
        })
    }
    fn delete(&self, _: &str, which: &StoragePredicate) -> StorageResult<usize> {
        self.access(Refuse::Writes, |rows| rows.extract_if(.., |row| matches(row, which)).count())
    }
    fn count(&self, table: &str, which: Option<&StoragePredicate>) -> StorageResult<usize> {
        self.query(table, which, &[], None, None).map(|rows| rows.len())
    }
    fn query(
        &self, _: &str, which: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        self.access(Refuse::Reads, |rows| {
            rows.iter().filter(|row| which.is_none_or(|w| matches(row, w))).cloned().map(|mut row| {
                if self.coerce_note { row.insert("note".into(), TypedValue::Int(1)); }
                StorageRow::new(row)
            }).collect()
        })
    }
}

fn row(id: &str, note: &str) -> Values {
    values(&[("kind", "k"), ("id", id), ("note", note)], &[])
}

#[test]
fn counts_only_the_rows_a_successful_write_changed() {
    type Op = fn(&dyn RowStore) -> bool;
    let ops: [(&str, Op, usize, usize); 15] = [
        ("upsert coerced note", |s| s.upsert("t", row("1", "1"), &keys(&["kind", "id"])).is_ok(), 1, 1),
        ("insert", |s| s.insert("t", row("4", "a")).is_ok(), 1, 1),
        ("insert_sync", |s| s.insert_sync("t", row("4", "a")).is_ok(), 1, 1),
        ("upsert absent key", |s| s.upsert("t", row("4", "a"), &keys(&["kind", "id"])).is_ok(), 1, 1),
        ("upsert identical row", |s| s.upsert("t", row("1", "a"), &keys(&["kind", "id"])).is_ok(), 0, 1),
        ("upsert identical second row", |s| s.upsert("t", row("2", "a"), &keys(&["kind", "id"])).is_ok(), 0, 1),
        ("upsert one differing column", |s| s.upsert("t", row("1", "b"), &keys(&["kind", "id"])).is_ok(), 1, 1),
        ("upsert without keys", |s| s.upsert("t", row("1", "a"), &[]).is_ok(), 1, 1),
        ("upsert_sync identical row", |s| s.upsert_sync("t", row("1", "a"), &keys(&["kind", "id"])).is_ok(), 0, 1),
        ("upsert_sync one differing column", |s| s.upsert_sync("t", row("1", "b"), &keys(&["kind", "id"])).is_ok(), 1, 1),
        ("update one of three", |s| s.update("t", values(&[("note", "a")], &[]), &eq("t", "kind", "k")).is_ok(), 1, 3),
        ("update identical", |s| s.update("t", values(&[("note", "a")], &[]), &eq("t", "id", "1")).is_ok(), 0, 1),
        ("update no match", |s| s.update("t", values(&[("note", "a")], &[]), &eq("t", "id", "9")).is_ok(), 0, 0),
        ("delete", |s| s.delete("t", &eq("t", "kind", "k")).is_ok(), 3, 3),
        ("delete_sync", |s| s.delete_sync("t", &eq("t", "note", "a")).is_ok(), 2, 2),
    ];
    for (name, op, expected, unread) in ops {
        for (refuse, expected) in [(Refuse::Nothing, expected), (Refuse::Reads, unread), (Refuse::Writes, 0)] {
            let first = if name == "upsert coerced note" { row("1", "1") } else { row("1", "a") };
            let rows = Rows { rows: Mutex::new(vec![first, row("2", "a"), row("3", "b")]), refuse, coerce_note: name == "upsert coerced note" };
            let counting = CountingStore { store: &rows, changed: AtomicUsize::new(0) };
            assert_eq!(op(&counting), refuse != Refuse::Writes, "{name}, refused: {refuse:?}");
            assert_eq!(counting.changed.into_inner(), expected, "{name}, refused: {refuse:?}");
        }
    }
}
