use super::list_cell::list_cell;
use ccsrv_db::persistence_kit::StorageRow;
use cjin_store::States;

pub(super) fn decode_states(row: &StorageRow) -> Result<States, String> {
    let files = list_cell(row, "files", "files", |text| serde_json::from_str(text));
    let outside = list_cell(row, "outside", "outside hashes", |text| serde_json::from_str(text));
    match (files, outside) {
        (Ok(files), Ok(outside)) => Ok(States { files, outside }),
        (Err(files), Err(outside)) => Err(format!("{files}; {outside}")),
        (Err(reason), _) | (_, Err(reason)) => Err(reason),
    }
}

#[cfg(test)]
#[path = "decode_states_tests.rs"]
mod tests;
