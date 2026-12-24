use super::predicates::{eq, Values};
use ccsrv_db::persistence_kit::{RowStore, TypedValue};
use ccsrv_db::{text_of, Db, DbError};
use cjin_rows::{env_digest, ABSENT, ENV};

pub(super) fn digested_rows(store: &dyn RowStore, table: &str, column: &str) -> Result<Vec<(Values, Values)>, DbError> {
    let filter = match table {
        "input_blocks" | "crate_builds" => None,
        "receipt_caller_env" => Some(super::not_config_digest::not_config_digest()),
        _ => Some(eq(table, "kind", ENV)),
    };
    let mut changed = Vec::new();
    for row in store.query(table, filter.as_ref(), &[], None, None).map_err(Db::kit)? {
        let value = text_of(&row, column);
        let digested = if filter.is_some() { digested_value(&value) } else { digested_block(&value)? };
        if let Some(digested) = digested {
            let mut new = row.values.clone();
            new.insert(column.into(), TypedValue::Text(digested));
            changed.push((row.values, new));
        }
    }
    Ok(changed)
}

fn digested_value(value: &str) -> Option<String> {
    (value != ABSENT).then(|| env_digest(Some(value.as_bytes())))
}

fn digested_block(text: &str) -> Result<Option<String>, DbError> {
    let Ok(mut rows) = super::decode_rows(text) else { return Ok(None) };
    let mut changed = false;
    for row in rows.iter_mut().filter(|row| row.kind == ENV) {
        if let Some(digested) = digested_value(&row.hash) {
            row.hash = digested;
            changed = true;
        }
    }
    if !changed {
        return Ok(None);
    }
    super::encode_rows(&rows).map(Some).map_err(DbError::Backend)
}
