use super::{builds_of::builds_of, sets::Sets};
use ccsrv_db::persistence_kit::{RowStore, StorageRow, TypedValue::Int};
use ccsrv_db::DbError;
use std::collections::BTreeSet;

pub(crate) fn sets_of(store: &dyn RowStore, rows: &[StorageRow]) -> Result<Sets, DbError> {
    let ids: BTreeSet<_> = rows.iter().filter_map(|row| match row.get("versions") {
        Some(Int(id)) if *id != 0 => Some(*id),
        _ => None,
    }).collect();
    if ids.is_empty() {
        return Ok(Sets::new());
    }
    builds_of(store, &ids)
}

#[cfg(test)]
#[path = "sets_of_tests.rs"]
mod tests;
