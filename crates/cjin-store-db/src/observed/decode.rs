use super::time_of::time_of;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{Int, Null, Text}};
use cjin_store::{read_record, Observation};
use super::sets::Sets;

pub(super) fn decode(row: &StorageRow, sets: Option<&Sets>) -> Result<Observation, String> {
    let forgotten = match row.get("forgotten") {
        Some(Int(n)) => Some(*n),
        _ => None,
    };
    let text = |field: &str| match row.get(field) {
        Some(Text(value)) => Some(value.as_str()),
        _ => None,
    };
    read_record(forgotten, text("id"), time_of(row), text("outcome"), || build_of(row, sets))
}

fn build_of(row: &StorageRow, sets: Option<&Sets>) -> Result<Option<String>, String> {
    let from_set = match (row.get("versions"), sets) {
        (Some(Int(0)), _) | (None | Some(Int(_)), None) => None,
        (Some(Int(version)), Some(sets)) => sets.get(version).cloned()
            .unwrap_or_else(|| Err("no version set".into()))?,
        _ => return Err("unreadable versions".into()),
    };
    match row.get("build") {
        Some(Text(build)) => Ok(Some(build.clone())),
        None | Some(Null) => Ok(from_set),
        _ => Err("unreadable build".into()),
    }
}

#[cfg(test)]
#[path = "decode_tests.rs"]
mod tests;
