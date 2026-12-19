use ccsrv_db::persistence_kit::StorageRow;
use ccsrv_db::text_of;
use cjin_store::States;

pub(super) fn decode_states(row: &StorageRow) -> Option<States> {
    Some(States {
        files: serde_json::from_str(&text_of(row, "files")).ok()?,
        outside: serde_json::from_str(&text_of(row, "outside")).ok()?,
    })
}
