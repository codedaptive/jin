use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{Int, Null, Text}};
use cjin_store::OpenCall;

pub(super) fn readable_call(row: &StorageRow) -> Option<OpenCall> {
    let (Some(Int(id)), Some(Int(pid)), Some(Int(started_ms))) = (row.get("id"), row.get("pid"), row.get("started_ms")) else {
        return None;
    };
    let texts = ["folder", "kind", "last_write"].iter().all(|column| matches!(row.get(column), Some(Text(_))));
    if !texts || !matches!(row.get("head"), None | Some(Null | Text(_))) {
        return None;
    }
    Some(OpenCall { id: *id, pid: u32::try_from(*pid).ok()?, started_ms: *started_ms })
}

#[cfg(test)]
#[path = "readable_call_tests.rs"]
mod tests;
