use crate::calls::readable_call::TypedRow;
use ccsrv_db::persistence_kit::StorageRow;

pub(crate) fn list_cell<T>(
    row: &StorageRow,
    column: &str,
    name: &str,
    parse: impl FnOnce(&str) -> serde_json::Result<T>,
) -> Result<T, String> {
    parse(row.text_in(column, name)?).map_err(|_| format!("its {name} cannot be parsed"))
}

#[cfg(test)]
#[path = "list_cell_tests.rs"]
mod tests;
