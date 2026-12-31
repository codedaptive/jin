use ccsrv_db::persistence_kit::{StorageRow, TypedValue};

pub(super) fn row_key_cells<K: AsRef<str>>(row: &StorageRow, key: &[K]) -> Vec<Option<TypedValue>> {
    key.iter().map(|column| row.get(column.as_ref()).cloned()).collect()
}

#[cfg(test)]
#[path = "row_key_cells_tests.rs"]
mod tests;
