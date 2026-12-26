use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{Int, Null, Text}};
use cjin_store::OpenCall;

pub(super) fn readable_call(row: &StorageRow) -> Result<OpenCall, String> {
    let int = |column| match row.get(column) {
        Some(Int(value)) => Some(*value),
        _ => None,
    };
    let text = |column| matches!(row.get(column), Some(Text(_)));
    let id = int("id");
    let pid = int("pid").and_then(|pid| u32::try_from(pid).ok());
    let started_ms = int("started_ms");
    let wrong: Vec<String> = [
        ("id", "id", id.is_some()),
        ("pid", "process id", pid.is_some()),
        ("started_ms", "start time", started_ms.is_some()),
        ("folder", "folder", text("folder")),
        ("kind", "kind", text("kind")),
        ("last_write", "last write time", text("last_write")),
        ("head", "commit", matches!(row.get("head"), None | Some(Null | Text(_)))),
    ]
    .into_iter()
    .filter(|(_, _, readable)| !readable)
    .map(|(column, name, _)| reason(row, column, name))
    .collect();
    match (id, pid, started_ms) {
        (Some(id), Some(pid), Some(started_ms)) if wrong.is_empty() => Ok(OpenCall { id, pid, started_ms }),
        _ => Err(wrong.join("; ")),
    }
}

fn reason(row: &StorageRow, column: &str, name: &str) -> String {
    match row.get(column) {
        None | Some(Null) => format!("it has no {name}"),
        _ => format!("its {name} cannot be read"),
    }
}

#[cfg(test)]
#[path = "readable_call_tests.rs"]
mod tests;
