use super::predicates::{eq, keys, values};
use ccsrv_db::persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};
use ccsrv_db::{int_of, text_of, Db, DbError};
use cjin_rows::{env_digest, ENV};

const PENDING: &str = "env_digest_pending";
const REWRITE: i64 = 0;
const VACUUM: i64 = 1;

fn pending(store: &dyn RowStore) -> Result<Option<i64>, DbError> {
    let rows = store.query(PENDING, None, &[], Some(1), None).map_err(Db::kit)?;
    Ok(rows.first().map(|row| int_of(row, "slot")))
}

pub(super) fn digest_env(db: &Db) -> Result<(), DbError> {
    match db.read(pending)? {
        Some(REWRITE) if db.write(rewrite)? => (),
        Some(VACUUM) => (),
        _ => return Ok(()),
    }
    db.vacuum()?;
    db.write(|store| {
        store.delete(PENDING, &StoragePredicate::IsTrue).map_err(Db::kit)?;
        Ok(())
    })
}

fn rewrite(store: &dyn RowStore) -> Result<bool, DbError> {
    let slot = pending(store)?;
    if slot == Some(REWRITE) {
        rewrite_values(store, "inventory_rows", "hash", &["source", "key", "kind", "name"])?;
        rewrite_values(store, "registration_rows", "hash", &["test", "key", "kind", "name"])?;
        rewrite_values(store, "input_rows", "hash", &["position"])?;
        rewrite_values(store, "paths", "hash", &["kind", "name", "hash", "test", "key"])?;
        rewrite_values(store, "row_hashes", "hash", &["kind", "name", "hash"])?;
        rewrite_values(store, "groups", "member_hash", &["name", "hash", "kind", "member"])?;
        rewrite_values(store, "receipt_caller_env", "value", &["receipt", "name"])?;
        rewrite_blocks(store, "input_blocks", "data", &["id"])?;
        rewrite_blocks(store, "crate_builds", "reads", &["unit", "artifact"])?;
        store.delete(PENDING, &StoragePredicate::IsTrue).map_err(Db::kit)?;
        store.upsert(PENDING, values(&[], &[("slot", VACUUM)]), &keys(&["slot"])).map_err(Db::kit)?;
        return Ok(true);
    }
    Ok(slot == Some(VACUUM))
}

fn digest(value: &str) -> String {
    env_digest((value != "-").then_some(value.as_bytes()))
}

fn rewrite_values(store: &dyn RowStore, table: &str, column: &str, key: &[&str]) -> Result<(), DbError> {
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
        let hash = digest(&text_of(&row, column));
        row.values.insert(column.into(), TypedValue::Text(hash));
        store.upsert(table, row.values, &columns).map_err(Db::kit)?;
    }
    Ok(())
}

fn rewrite_blocks(store: &dyn RowStore, table: &str, column: &str, key: &[&str]) -> Result<(), DbError> {
    let columns = keys(key);
    for mut block in store.query(table, None, &[], None, None).map_err(Db::kit)? {
        let Ok(mut rows) = super::decode_rows(&text_of(&block, column)) else {
            let predicate = StoragePredicate::And(key.iter().map(|&name| {
                StoragePredicate::Eq(Column::new(table, name), block.values[name].clone())
            }).collect());
            store.delete(table, &predicate).map_err(Db::kit)?;
            continue;
        };
        let mut changed = false;
        for row in rows.iter_mut().filter(|row| row.kind == ENV) {
            row.hash = digest(&row.hash);
            changed = true;
        }
        if changed {
            let data = super::encode_rows(&rows).map_err(DbError::Backend)?;
            block.values.insert(column.into(), TypedValue::Text(data));
            store.upsert(table, block.values, &columns).map_err(Db::kit)?;
        }
    }
    Ok(())
}
