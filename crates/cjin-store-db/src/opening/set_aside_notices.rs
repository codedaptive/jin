use super::env_digest_rewritten::env_digest_rewritten;
use super::env_rewrite_notice::env_rewrite_notice;
use super::env_rewrite_owner::env_rewrite_owner;
use super::env_variable::env_variable;
use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::{Unmet, LEFT_AS_IT_IS};
use ccsrv_db::persistence_kit::{RowStore, StorageRow, TableDeclaration, TypedValue};
use ccsrv_db::DbError;

pub(super) fn set_aside_notices(
    store: &dyn RowStore, table: &TableDeclaration, column: &str, row: &StorageRow, digest: Option<&TypedValue>,
) -> Result<Option<Unmet>, DbError> {
    let identity = || table.primary_key.iter().map(|key| match digest {
        Some(value) if key == column => Some(value.clone()),
        _ => row.get(key).cloned(),
    }).collect();
    if digest.is_some() {
        let owner = env_rewrite_owner(store, &table.name, row)?;
        return Ok(Some(env_digest_rewritten(&table.name, identity(), &owner, env_variable(&table.name, row))));
    }
    if matches!(row.get(column), Some(TypedValue::Blob(_))) {
        return Ok(None);
    }
    let Err(reason) = row.text_in(column, "value") else { return Ok(None) };
    env_rewrite_notice(store, &table.name, row, identity(), LEFT_AS_IT_IS, Some(&reason))
}

#[cfg(test)]
#[path = "set_aside_notices_tests.rs"]
mod tests;
