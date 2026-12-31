use ccsrv_db::persistence_kit::{StorageRow, TypedValue::Int};

pub(super) fn time_of(row: &StorageRow) -> Option<i64> {
    match row.get("time") {
        Some(Int(time)) => Some(*time),
        _ => None,
    }
}

#[cfg(test)]
#[path = "time_of_tests.rs"]
mod tests;
