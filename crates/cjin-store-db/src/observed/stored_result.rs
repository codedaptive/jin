use super::{cleared::cleared, decode::decode, newest_time::newest_time, sets::Sets};
use crate::calls::readable_call::TypedRow;
use ccsrv_db::persistence_kit::StorageRow;
use cjin_store::{StoredResult, UNREADABLE_KEY};

pub(crate) fn stored_result(
    row: &StorageRow, serial: i64, sets: Option<&Sets>, output: Option<&StorageRow>,
    made: Option<((String, String), i64)>,
) -> StoredResult {
    let forgotten = cleared(row);
    let key = row.text_in("key", "key");
    let unread = if forgotten {
        None
    } else {
        decode(row, sets, output).err().or_else(|| key.is_err().then(|| UNREADABLE_KEY.into()))
    };
    StoredResult {
        serial,
        id: row.text_in("id", "id").unwrap_or_default().into(),
        key: key.unwrap_or_default().into(),
        outcome: row.text_in("outcome", "outcome").unwrap_or_default().into(),
        forgotten, made, time: newest_time(row), unread,
    }
}

#[cfg(test)]
#[path = "stored_result_tests.rs"]
mod tests;
