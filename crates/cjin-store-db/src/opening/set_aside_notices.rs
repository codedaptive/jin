use super::env_block_notices::env_block_notices;
use super::env_digest_rewritten::env_digest_rewritten;
use super::env_rewrite_owner::env_rewrite_owner;
use super::env_variable::env_variable;
use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::Unmet;
use crate::reads::decode_rows::decode_rows;
use crate::support::predicates::Values;
use ccsrv_db::persistence_kit::{RowStore, StorageRow, TableDeclaration};
use ccsrv_db::DbError;

pub(super) fn set_aside_notices(
    store: &dyn RowStore, table: &TableDeclaration, column: &str, rows: &[(Values, Values)],
) -> Result<Vec<Unmet>, DbError> {
    let mut notices = Vec::new();
    for (old, new) in rows {
        let row = StorageRow::new(old.clone());
        let owner = env_rewrite_owner(store, &table.name, &row)?;
        let identity: Vec<_> = table.primary_key.iter().map(|key| new.get(key).cloned()).collect();
        if matches!(table.name.as_str(), "input_blocks" | "crate_builds") {
            let Ok(block) = row.text_in(column, "rows").and_then(decode_rows) else { continue };
            env_block_notices(&table.name, &identity, &owner, &block, &mut notices);
        } else {
            notices.push(env_digest_rewritten(&table.name, identity, &owner, env_variable(&table.name, &row)));
        }
    }
    Ok(notices)
}

#[cfg(test)]
#[path = "set_aside_notices_tests.rs"]
mod tests;
