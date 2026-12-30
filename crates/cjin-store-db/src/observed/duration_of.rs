use crate::calls::readable_call::TypedRow;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::Null};

pub(crate) fn duration_of(row: &StorageRow) -> Result<Option<i64>, String> {
    match row.get("duration_ms") {
        None | Some(Null) => Ok(None),
        _ => row.int_in("duration_ms", "duration").map(Some),
    }
}
