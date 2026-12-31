#[path = "typed_row.rs"]
mod typed_row;
pub(crate) use typed_row::TypedRow;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::Null};
use cjin_store::OpenCall;

pub(super) fn readable_call(row: &StorageRow) -> Result<OpenCall, String> {
    let id = row.int_in("id", "id");
    let pid = row.int_in("pid", "process id").and_then(|pid| {
        u32::try_from(pid).map_err(|_| "its process id cannot be read".to_owned())
    });
    let started_ms = row.int_in("started_ms", "start time");
    let text_errors = [
        row.text_in("folder", "folder").err(),
        row.text_in("kind", "kind").err(),
        row.text_in("last_write", "last write time").err(),
        match row.get("head") {
            None | Some(Null) => None,
            _ => row.text_in("head", "commit").err(),
        },
    ];
    match (id, pid, started_ms) {
        (Ok(id), Ok(pid), Ok(started_ms)) if text_errors.iter().all(Option::is_none) => {
            Ok(OpenCall { id, pid, started_ms })
        }
        (id, pid, started_ms) => Err([id.err(), pid.err(), started_ms.err()].into_iter()
            .chain(text_errors).flatten().collect::<Vec<_>>().join("; ")),
    }
}

#[cfg(test)]
#[path = "readable_call_tests.rs"]
mod tests;
