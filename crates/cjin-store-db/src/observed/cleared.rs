use ccsrv_db::persistence_kit::{StorageRow, TypedValue::Int};

pub(crate) fn cleared(row: &StorageRow) -> bool {
    matches!(row.get("forgotten"), Some(Int(flag)) if *flag != 0)
}

#[cfg(test)]
#[path = "cleared_tests.rs"]
mod tests;
