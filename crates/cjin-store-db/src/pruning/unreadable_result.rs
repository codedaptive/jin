use super::unreadable::Unreadable;
use crate::calls::readable_call::TypedRow;
use crate::observed::{cleared, output_text, reason_of};
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{Int, Null, Text}};
use cjin_store::{known_outcome, UNKNOWN_OUTCOME, UNREADABLE_FORGOTTEN, UNREADABLE_KEY, UNREADABLE_TIME};
use std::collections::HashMap;

pub(super) fn unreadable_result(
    row: &StorageRow, sets: &HashMap<i64, Result<Option<String>, String>>, root_unreadable: bool,
    output: Option<&StorageRow>,
) -> Option<Unreadable> {
    let serial = row.int_in("serial", "serial").err();
    let serial_read = serial.is_none();
    let mut reasons: Vec<String> = serial.into_iter().collect();
    if !cleared(row) {
        if !matches!(row.get("forgotten"), Some(Int(_))) {
            reasons.push(UNREADABLE_FORGOTTEN.into());
        }
        if !matches!(row.get("id"), Some(Text(_))) {
            reasons.push("unreadable id".into());
        }
        if !matches!(row.get("time"), Some(Int(_))) {
            reasons.push(UNREADABLE_TIME.into());
        }
        match row.get("outcome") {
            Some(Text(outcome)) if known_outcome(outcome) => {}
            Some(Text(_)) => reasons.push(UNKNOWN_OUTCOME.into()),
            _ => reasons.push("unreadable outcome".into()),
        }
        match row.get("versions") {
            Some(Int(0)) => {}
            Some(Int(version)) => match sets.get(version) {
                Some(Ok(_)) => {}
                Some(Err(reason)) => reasons.push(reason.clone()),
                None => reasons.push("no version set".into()),
            },
            _ => reasons.push("unreadable versions".into()),
        }
        if root_unreadable {
            reasons.push(super::prune::UNREADABLE_VERSIONS.into());
        }
        if !matches!(row.get("build"), None | Some(Null | Text(_))) {
            reasons.push("unreadable build".into());
        }
        reasons.extend(reason_of(row).err());
        if serial_read {
            reasons.extend(output_text(output).err());
        }
        if !matches!(row.get("key"), Some(Text(_))) {
            reasons.push(UNREADABLE_KEY.into());
        }
    }
    (!reasons.is_empty()).then(|| Unreadable {
        id: row.get("id").cloned(),
        serial: row.get("serial").cloned(),
        reason: reasons.join("; "),
    })
}

#[cfg(test)]
#[path = "unreadable_result_tests.rs"]
mod tests;
