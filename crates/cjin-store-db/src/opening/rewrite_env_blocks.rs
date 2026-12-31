use super::digest_env_block::digest_env_block;
use super::env_block_notices::env_block_notices;
use super::env_rewrite_owner::env_rewrite_owner;
use super::row_key_cells::row_key_cells;
use crate::calls::unmet::{unread_stored, Unmet, LEFT_AS_IT_IS};
use crate::support::predicates::keys;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError};

pub(super) fn rewrite_env_blocks(
    store: &dyn RowStore, table: &str, column: &str, key: &[&str], unmet: &mut Vec<Unmet>,
) -> Result<(), DbError> {
    let columns = keys(key);
    let collective = match table {
        "input_blocks" => "the store's input blocks",
        _ => "the store's build records",
    };
    for mut block in store.query(table, None, &[], None, None).map_err(Db::kit)? {
        let identity = row_key_cells(&block, key);
        let digested = digest_env_block(&block, column, true, |rows| {
            let owner = env_rewrite_owner(store, table, &block)?;
            env_block_notices(table, &identity, &owner, rows, true, unmet);
            Ok(())
        })?;
        match digested {
            Ok(Some(data)) => {
                block.values.insert(column.into(), data);
                store.upsert(table, block.values, &columns).map_err(Db::kit)?;
            }
            Ok(None) => {}
            Err(reason) => unmet.push(unread_stored(table, identity, collective, LEFT_AS_IT_IS, &reason)),
        }
    }
    Ok(())
}
