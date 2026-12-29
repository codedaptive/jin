use super::env_digest_pending::env_digest_pending;
use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::{unread_stored, Unmet, LEFT_AS_IT_IS};
use crate::support::digested_value_cell::digested_value_cell;
use crate::support::predicates::{eq, keys, values};
use ccsrv_db::persistence_kit::{RowStore, StoragePredicate, StorageRow, TypedValue};
use ccsrv_db::{Db, DbError};
use cjin_rows::{env_digest, ENV};

const PENDING: &str = "env_digest_pending";
const REWRITE: i64 = 0;
const VACUUM: i64 = 1;

pub(super) fn digest_env(db: &Db) -> Result<Vec<Unmet>, DbError> {
    let (vacuum, unmet) = match db.read(env_digest_pending)? {
        Some(Ok(REWRITE)) => db.write(rewrite)?,
        slot => settled(slot),
    };
    if vacuum {
        db.vacuum()?;
        db.write(|store| {
            store.delete(PENDING, &StoragePredicate::IsTrue).map_err(Db::kit)?;
            Ok(())
        })?;
    }
    Ok(unmet)
}

fn settled(slot: Option<Result<i64, String>>) -> (bool, Vec<Unmet>) {
    match slot {
        Some(Err(reason)) => {
            let owner = "the store's environment digest step";
            (false, vec![unread_stored(PENDING, vec![], owner, LEFT_AS_IT_IS, &reason)])
        }
        slot => (slot == Some(Ok(VACUUM)), Vec::new()),
    }
}

fn rewrite(store: &dyn RowStore) -> Result<(bool, Vec<Unmet>), DbError> {
    let slot = env_digest_pending(store)?;
    if slot != Some(Ok(REWRITE)) {
        return Ok(settled(slot));
    }
    let mut unmet = Vec::new();
    rewrite_values(store, "inventory_rows", "hash", &["source", "key", "kind", "name"], &mut unmet)?;
    rewrite_values(store, "registration_rows", "hash", &["test", "key", "kind", "name"], &mut unmet)?;
    rewrite_values(store, "input_rows", "hash", &["position"], &mut unmet)?;
    rewrite_values(store, "paths", "hash", &["kind", "name", "hash", "test", "key"], &mut unmet)?;
    rewrite_values(store, "row_hashes", "hash", &["kind", "name", "hash"], &mut unmet)?;
    rewrite_values(store, "groups", "member_hash", &["name", "hash", "kind", "member"], &mut unmet)?;
    rewrite_values(store, "receipt_caller_env", "value", &["receipt", "name"], &mut unmet)?;
    rewrite_blocks(store, "input_blocks", "data", &["id"], &mut unmet)?;
    rewrite_blocks(store, "crate_builds", "reads", &["unit", "artifact"], &mut unmet)?;
    store.delete(PENDING, &StoragePredicate::IsTrue).map_err(Db::kit)?;
    store.upsert(PENDING, values(&[], &[("slot", VACUUM)]), &keys(&["slot"])).map_err(Db::kit)?;
    Ok((true, unmet))
}

fn digest(value: &str) -> String {
    env_digest((value != "-").then_some(value.as_bytes()))
}

fn identity(row: &StorageRow, key: &[&str]) -> Vec<Option<TypedValue>> {
    key.iter().map(|column| row.get(column).cloned()).collect()
}

fn rewrite_values(
    store: &dyn RowStore, table: &str, column: &str, key: &[&str], unmet: &mut Vec<Unmet>,
) -> Result<(), DbError> {
    let filter = match table {
        "receipt_caller_env" => super::not_config_digest::not_config_digest(),
        _ => eq(table, "kind", ENV),
    };
    let rows = store.query(table, Some(&filter), &[], None, None).map_err(Db::kit)?;
    if key.contains(&column) {
        store.delete(table, &filter).map_err(Db::kit)?;
    }
    let columns = keys(key);
    for mut row in rows {
        let owner = || match (table, row.get("name")) {
            ("receipt_caller_env", Some(TypedValue::Text(name))) => name.as_str(),
            _ => "the store's environment values",
        };
        let replacement = match (table, column, row.get(column)) {
            ("receipt_caller_env", "value", Some(cell @ (TypedValue::Text(_) | TypedValue::Blob(_)))) => {
                let Some(hash) = digested_value_cell(cell) else { continue };
                if matches!(cell, TypedValue::Blob(_)) {
                    unmet.push(unread_stored(table, identity(&row, key), owner(),
                        "its value is replaced by its digest.", "its value is not text"));
                }
                Ok(hash)
            }
            _ => row.text_in(column, "value").map(|value| TypedValue::Text(digest(value))),
        };
        match replacement {
            Ok(hash) => {
                row.values.insert(column.into(), hash);
            }
            Err(reason) => {
                unmet.push(unread_stored(table, identity(&row, key), owner(), LEFT_AS_IT_IS, &reason));
                if !key.contains(&column) {
                    continue;
                }
            }
        }
        store.upsert(table, row.values, &columns).map_err(Db::kit)?;
    }
    Ok(())
}

fn rewrite_blocks(
    store: &dyn RowStore, table: &str, column: &str, key: &[&str], unmet: &mut Vec<Unmet>,
) -> Result<(), DbError> {
    let columns = keys(key);
    let owner = match table {
        "input_blocks" => "the store's input blocks",
        _ => "the store's build records",
    };
    for mut block in store.query(table, None, &[], None, None).map_err(Db::kit)? {
        let decoded = block.text_in(column, "rows").and_then(|text| {
            crate::reads::decode_rows::decode_rows(text).map_err(|_| "its rows cannot be decoded".to_string())
        });
        let mut rows = match decoded {
            Ok(rows) => rows,
            Err(reason) => {
                unmet.push(unread_stored(table, identity(&block, key), owner, LEFT_AS_IT_IS, &reason));
                continue;
            }
        };
        let mut changed = false;
        for row in rows.iter_mut().filter(|row| row.kind == ENV) {
            row.hash = digest(&row.hash);
            changed = true;
        }
        if changed {
            let data = crate::reads::encode_rows::encode_rows(&rows).map_err(DbError::Backend)?;
            block.values.insert(column.into(), TypedValue::Text(data));
            store.upsert(table, block.values, &columns).map_err(Db::kit)?;
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "digest_env_tests.rs"]
mod tests;
