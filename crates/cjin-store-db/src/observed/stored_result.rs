use super::{cleared::cleared, decode::decode, newest_time::newest_time, sets::Sets};
use ccsrv_db::persistence_kit::{StorageRow, TypedValue};
use ccsrv_db::{int_of, text_of};
use cjin_store::{StoredResult, UNREADABLE_KEY};

pub(crate) fn stored_result(
    row: &StorageRow, sets: Option<&Sets>, output: Option<&StorageRow>, made: Option<((String, String), i64)>,
) -> StoredResult {
    let forgotten = cleared(row);
    let unread = if forgotten {
        None
    } else {
        decode(row, sets, output).err().or_else(|| {
            (!matches!(row.get("key"), Some(TypedValue::Text(_)))).then(|| UNREADABLE_KEY.into())
        })
    };
    StoredResult {
        serial: int_of(row, "serial"), id: text_of(row, "id"), key: text_of(row, "key"), outcome: text_of(row, "outcome"),
        forgotten, made, time: newest_time(row), unread,
    }
}

#[cfg(test)]
#[path = "stored_result_tests.rs"]
mod tests;
