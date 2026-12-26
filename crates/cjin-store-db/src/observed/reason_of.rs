use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{Null, Text}};
use cjin_rows::Reason;

pub(crate) fn reason_of(row: &StorageRow) -> Result<Option<Reason>, String> {
    match row.get("reason") {
        Some(Text(reason)) => Reason::parse(reason).map(Some).ok_or_else(|| "its reason is not one Jin writes".into()),
        None | Some(Null) => Ok(None),
        _ => Err("its reason is not text".into()),
    }
}

#[cfg(test)]
#[path = "reason_of_tests.rs"]
mod tests;
