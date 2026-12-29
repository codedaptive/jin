use super::digest_env_block::digest_env_block;
use super::env_block_notices::env_block_notices;
use super::env_rewrite_owner::env_rewrite_owner;
use super::row_key_cells::row_key_cells;
use super::set_aside_notices::set_aside_notices;
use crate::calls::unmet::{unread_stored, Unmet, LEFT_AS_IT_IS};
use crate::support::digested_value_cell::digested_value_cell;
use crate::support::predicates::{eq, Values};
use ccsrv_db::persistence_kit::{RowStore, StorageRow, TableDeclaration, TypedValue};
use ccsrv_db::{Db, DbError};
use cjin_rows::ENV;

pub(super) fn digested_rows(
    store: &dyn RowStore, table: &TableDeclaration, column: &str, mut notices: Option<&mut Vec<Unmet>>,
) -> Result<Vec<(Values, TypedValue)>, DbError> {
    let filter = match table.name.as_str() {
        "input_blocks" | "crate_builds" => None,
        "receipt_caller_env" => Some(super::not_config_digest::not_config_digest()),
        _ => Some(eq(&table.name, "kind", ENV)),
    };
    let mut changed = Vec::new();
    for row in store.query(&table.name, filter.as_ref(), &[], None, None).map_err(Db::kit)? {
        let digest = if filter.is_some() {
            let value = row.get(column).and_then(digested_value_cell);
            if let Some(notices) = notices.as_deref_mut() {
                notices.extend(set_aside_notices(store, table, column, &row, value.as_ref())?);
            }
            value
        } else {
            digested_block(store, table, column, &row, notices.as_deref_mut())?
        };
        if let Some(value) = digest {
            changed.push((row.values, value));
        }
    }
    Ok(changed)
}

fn digested_block(
    store: &dyn RowStore, table: &TableDeclaration, column: &str, row: &StorageRow, mut notices: Option<&mut Vec<Unmet>>,
) -> Result<Option<TypedValue>, DbError> {
    let result = digest_env_block(row, column, false, |rows| {
        if let Some(notices) = notices.as_deref_mut() {
            let owner = env_rewrite_owner(store, &table.name, row)?;
            env_block_notices(&table.name, &row_key_cells(row, &table.primary_key), &owner, rows, false, notices);
        }
        Ok(())
    })?;
    match result {
        Ok(data) => Ok(data),
        Err(reason) => {
            if let Some(notices) = notices {
                let owner = env_rewrite_owner(store, &table.name, row)?;
                notices.push(unread_stored(&table.name, row_key_cells(row, &table.primary_key), &owner, LEFT_AS_IT_IS, &reason));
            }
            Ok(None)
        }
    }
}

#[cfg(test)]
#[path = "digested_rows_tests.rs"]
mod tests;
