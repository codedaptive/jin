use crate::support::predicates::{eq, Values};
use ccsrv_db::persistence_kit::{RowStore, TypedValue};
use ccsrv_db::{Db, DbError};
use cjin_rows::{env_digest, ABSENT, ENV};

pub(super) fn digested_rows(store: &dyn RowStore, table: &str, column: &str) -> Result<Vec<(Values, Values)>, DbError> {
    let filter = match table {
        "input_blocks" | "crate_builds" => None,
        "receipt_caller_env" => Some(super::not_config_digest::not_config_digest()),
        _ => Some(eq(table, "kind", ENV)),
    };
    let mut changed = Vec::new();
    for row in store.query(table, filter.as_ref(), &[], None, None).map_err(Db::kit)? {
        let digested = match (&filter, row.get(column)) {
            (Some(_), Some(cell)) => digested_value_cell(cell),
            (None, Some(TypedValue::Text(text))) => digested_block(text)?,
            _ => continue,
        };
        if let Some(digested) = digested {
            let mut new = row.values.clone();
            new.insert(column.into(), TypedValue::Text(digested));
            changed.push((row.values, new));
        }
    }
    Ok(changed)
}

fn digested_value_cell(cell: &TypedValue) -> Option<String> {
    match cell {
        TypedValue::Text(value) => digested_value(value.as_bytes()),
        TypedValue::Blob(bytes) => digested_value(bytes),
        _ => None,
    }
}

fn digested_value(bytes: &[u8]) -> Option<String> {
    (bytes != ABSENT.as_bytes()).then(|| env_digest(Some(bytes)))
}

fn digested_block(text: &str) -> Result<Option<String>, DbError> {
    let Ok(mut rows) = crate::reads::decode_rows::decode_rows(text) else { return Ok(None) };
    let mut changed = false;
    for row in rows.iter_mut().filter(|row| row.kind == ENV) {
        if let Some(digested) = digested_value(row.hash.as_bytes()) {
            row.hash = digested;
            changed = true;
        }
    }
    if !changed {
        return Ok(None);
    }
    crate::reads::encode_rows::encode_rows(&rows).map(Some).map_err(DbError::Backend)
}

#[cfg(test)]
#[path = "digested_rows_tests.rs"]
mod tests;
