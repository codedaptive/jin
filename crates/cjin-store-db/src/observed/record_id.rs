use ccsrv_db::persistence_kit::{StorageRow, TypedValue::Text};

pub(super) fn record_id(row: &StorageRow) -> &str {
    match row.get("id") {
        Some(Text(id)) => id,
        _ => "",
    }
}

#[cfg(test)]
#[path = "record_id_tests.rs"]
mod tests;
