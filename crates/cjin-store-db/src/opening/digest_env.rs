use super::env_digest_pending::env_digest_pending;
use super::env_digest_rewritten::env_digest_rewritten;
use super::env_rewrite_notice::env_rewrite_notice;
use super::env_rewrite_owner::env_rewrite_owner;
use super::env_variable::env_variable;
use super::rewrite_env_blocks::rewrite_env_blocks;
use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::{unread_stored, Unmet, LEFT_AS_IT_IS};
use crate::support::digested_value_cell::digested_value_cell;
use crate::support::predicates::{eq, keys, values};
use ccsrv_db::persistence_kit::{RowStore, StoragePredicate, StorageRow, TypedValue};
use ccsrv_db::{Db, DbError};
use cjin_rows::{ENV, UNSET};

const PENDING: &str = "env_digest_pending";
const REWRITE: i64 = 0;
const VACUUM: i64 = 1;
const NORMALIZED: &str = "its absent value is normalized to unset.";

pub(super) fn digest_env(db: &Db, notices: &mut Vec<Unmet>) -> Result<(), DbError> {
    let (vacuum, unmet) = match db.read(env_digest_pending)? {
        Some(Ok(REWRITE)) => db.write(rewrite)?,
        slot => settled(slot),
    };
    notices.extend(unmet);
    if vacuum {
        db.vacuum()?;
        db.write(|store| {
            store.delete(PENDING, &StoragePredicate::IsTrue).map_err(Db::kit)?;
            Ok(())
        })?;
    }
    Ok(())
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
    rewrite_values(store, "row_hashes", "hash", &["kind", "name", "hash"], &mut unmet)?;
    rewrite_values(store, "paths", "hash", &["kind", "name", "hash", "test", "key"], &mut unmet)?;
    rewrite_values(store, "groups", "member_hash", &["name", "hash", "kind", "member"], &mut unmet)?;
    rewrite_values(store, "receipt_caller_env", "value", &["receipt", "name"], &mut unmet)?;
    rewrite_env_blocks(store, "input_blocks", "data", &["id"], &mut unmet)?;
    rewrite_env_blocks(store, "crate_builds", "reads", &["unit", "artifact"], &mut unmet)?;
    store.delete(PENDING, &StoragePredicate::IsTrue).map_err(Db::kit)?;
    store.upsert(PENDING, values(&[], &[("slot", VACUUM)]), &keys(&["slot"])).map_err(Db::kit)?;
    Ok((true, unmet))
}

fn value_digest(row: &StorageRow, column: &str) -> Result<Option<TypedValue>, String> {
    let cell = row.get(column);
    if !matches!(cell, Some(TypedValue::Blob(_))) {
        row.text_in(column, "value")?;
    }
    Ok(cell.and_then(digested_value_cell))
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
    let rekey = key.contains(&column);
    if rekey {
        store.delete(table, &filter).map_err(Db::kit)?;
    }
    let columns = keys(key);
    for mut row in rows {
        let changed = rewrite_value(store, table, column, key, &mut row, unmet)?;
        if changed || rekey {
            store.upsert(table, row.values, &columns).map_err(Db::kit)?;
        }
    }
    Ok(())
}

fn rewrite_value(
    store: &dyn RowStore, table: &str, column: &str, key: &[&str], row: &mut StorageRow, unmet: &mut Vec<Unmet>,
) -> Result<bool, DbError> {
    let replacement = value_digest(row, column);
    if let Ok(Some(hash)) = replacement {
        let owner = env_rewrite_owner(store, table, row)?;
        row.values.insert(column.into(), hash);
        unmet.push(env_digest_rewritten(table, identity(row, key), &owner, env_variable(table, row)));
        return Ok(true);
    }
    let normalize = replacement.is_ok() && table != "receipt_caller_env";
    let stored = row.clone();
    if normalize {
        row.values.insert(column.into(), TypedValue::Text(UNSET.into()));
    }
    let disposition = if normalize { NORMALIZED } else { LEFT_AS_IT_IS };
    let reason = replacement.as_ref().err().map(String::as_str);
    unmet.extend(env_rewrite_notice(store, table, &stored, identity(row, key), disposition, reason)?);
    Ok(normalize)
}

#[cfg(test)]
#[path = "digest_env_tests.rs"]
mod tests;
