use super::env_rewrite_owner::env_rewrite_owner;
use super::env_variable::env_variable;
use super::escape_env_variable::escape_env_variable;
use crate::calls::unmet::{unread_stored, Unmet};
use ccsrv_db::persistence_kit::{RowStore, StorageRow, TypedValue};
use ccsrv_db::DbError;

pub(super) const NORMALIZED: &str = "its absent value is normalized to unset.";

pub(super) fn env_rewrite_notice(
    store: &dyn RowStore, table: &str, row: &StorageRow, identity: Vec<Option<TypedValue>>,
    disposition: &'static str, reason: Option<&str>,
) -> Result<Option<Unmet>, DbError> {
    let (name, reason) = match (env_variable(table, row), reason) {
        (Some(variable), reason) if disposition == NORMALIZED || matches!(table, "input_rows" | "row_hashes") => {
            let variable = escape_env_variable(variable);
            let reason = match reason {
                Some(reason) => format!("{variable}: {reason}"),
                None => variable,
            };
            (env_rewrite_owner(store, table, row)?, reason)
        }
        (Some(_), None) => return Ok(None),
        (Some(variable), Some(reason)) => (variable.into(), reason.into()),
        (None, reason) => {
            let unread = "its name cannot be read";
            let reason = reason.map_or_else(|| unread.into(), |reason| format!("{unread}; {reason}"));
            (env_rewrite_owner(store, table, row)?, reason)
        }
    };
    Ok(Some(unread_stored(table, identity, &name, disposition, &reason)))
}

#[cfg(test)]
#[path = "env_rewrite_notice_tests.rs"]
mod tests;
