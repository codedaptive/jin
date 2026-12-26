//! Building predicates and rows for the kit.

use ccsrv_db::persistence_kit::{Column, StoragePredicate, TypedValue};
use std::collections::BTreeMap;

/// `table.column = value`.
pub(super) fn eq(table: &str, column: &str, value: &str) -> StoragePredicate {
    StoragePredicate::Eq(Column::new(table, column), TypedValue::Text(value.to_string()))
}

/// Every pair equal (`and`).
pub(super) fn all_eq(table: &str, pairs: &[(&str, &str)]) -> StoragePredicate {
    StoragePredicate::And(pairs.iter().map(|(c, v)| eq(table, c, v)).collect())
}

pub(super) type Values = BTreeMap<String, TypedValue>;

/// A row of text and integer values.
pub(super) fn values(text: &[(&str, &str)], ints: &[(&str, i64)]) -> Values {
    let mut row = BTreeMap::new();
    for (c, v) in text {
        row.insert(c.to_string(), TypedValue::Text(v.to_string()));
    }
    for (c, v) in ints {
        row.insert(c.to_string(), TypedValue::Int(*v));
    }
    row
}

/// The primary key columns, for an upsert.
pub(super) fn keys(columns: &[&str]) -> Vec<String> {
    columns.iter().map(|c| c.to_string()).collect()
}

pub(super) fn new_id_since(call: Option<(i64, u32)>) -> String {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let nanos = call.and_then(|(started_ms, _)| u128::try_from(started_ms).ok()).map_or_else(
        || std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos()),
        |ms| ms * 1_000_000,
    );
    let pid = call.map_or_else(std::process::id, |(_, pid)| pid);
    format!("{nanos:016x}-{pid:08x}-{n:016x}")
}
