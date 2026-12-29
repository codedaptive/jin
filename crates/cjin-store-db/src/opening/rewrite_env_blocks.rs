use super::env_block_notices::env_block_notices;
use super::env_rewrite_owner::env_rewrite_owner;
use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::{unread_stored, Unmet, LEFT_AS_IT_IS};
use crate::reads::{decode_rows::decode_rows, encode_rows::encode_rows};
use crate::support::predicates::keys;
use ccsrv_db::persistence_kit::{RowStore, TypedValue};
use ccsrv_db::{Db, DbError};
use cjin_rows::{env_digest, Row, ABSENT, ENV, UNSET};

pub(super) fn rewrite_env_blocks(
    store: &dyn RowStore, table: &str, column: &str, key: &[&str], unmet: &mut Vec<Unmet>,
) -> Result<(), DbError> {
    let columns = keys(key);
    let collective = match table {
        "input_blocks" => "the store's input blocks",
        _ => "the store's build records",
    };
    for mut block in store.query(table, None, &[], None, None).map_err(Db::kit)? {
        let identity: Vec<_> = key.iter().map(|column| block.get(column).cloned()).collect();
        let decoded = block.text_in(column, "rows").and_then(|text| {
            decode_rows(text).map_err(|_| "its rows cannot be decoded".to_string())
        });
        let mut rows = match decoded {
            Ok(rows) => rows,
            Err(reason) => {
                unmet.push(unread_stored(table, identity, collective, LEFT_AS_IT_IS, &reason));
                continue;
            }
        };
        let owner = env_rewrite_owner(store, table, &block)?;
        if !env_block_notices(table, &identity, &owner, &rows, unmet) {
            continue;
        }
        rewrite_rows(&mut rows);
        let data = encode_rows(&rows).map_err(DbError::Backend)?;
        block.values.insert(column.into(), TypedValue::Text(data));
        store.upsert(table, block.values, &columns).map_err(Db::kit)?;
    }
    Ok(())
}

fn rewrite_rows(rows: &mut [Row]) {
    for row in rows.iter_mut().filter(|row| row.kind == ENV) {
        row.hash = if row.hash == ABSENT { UNSET.into() } else { env_digest(Some(row.hash.as_bytes())) };
    }
}

#[cfg(test)]
#[path = "rewrite_env_blocks_tests.rs"]
mod tests;
