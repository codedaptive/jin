use super::{digested_rows::digested_rows, env_digest_pending::env_digest_pending, schema::schema, value_tables::value_tables};
use crate::line::{create_store, holds_table};
use super::{open_error::open_error, schema_versions::ENV_DIGEST, set_aside_notices::set_aside_notices};
use crate::calls::unmet::Unmet;
use ccsrv_db::persistence_kit::{Column, RowStore, SchemaDeclaration, StoragePredicate, TableDeclaration};
use ccsrv_db::{Db, DbError, OpenMode};
use cjin_store::{OpenError, SetAside};
use std::fs::File;
use std::path::Path;

pub(super) fn digest_set_aside(
    old: &Path, version: i32, new: &Path, set_aside: &mut Option<SetAside>, notices: &mut Vec<Unmet>,
) -> Result<(), OpenError> {
    let lock_path = old.with_extension("set-aside-lock");
    let unreadable = |e: std::io::Error| OpenError::Unreadable(format!("{}: {e}", lock_path.display()));
    let file = File::options().create(true).write(true).truncate(false).open(&lock_path).map_err(unreadable)?;
    file.lock().map_err(unreadable)?;
    if holds_table(new)? {
        return Ok(());
    }
    let (written, committed) = digest_values(old, version).map_err(open_error)?;
    notices.extend(committed);
    *set_aside = Some(SetAside { old: old.into(), new: new.into() });
    if let Some(db) = written {
        db.vacuum().map_err(open_error)?;
    }
    create_store(new)
}

fn digest_values(old: &Path, version: i32) -> Result<(Option<Db>, Vec<Unmet>), DbError> {
    if version >= ENV_DIGEST && !rewrite_unfinished(old, version)? {
        return Ok((None, Vec::new()));
    }
    let mut tables = value_tables(version);
    let lookups = schema(OpenMode::ReadOnly, version).tables.into_iter()
        .filter(|table| matches!(table.name.as_str(), "input_members" | "input_links"));
    let declared = tables.iter().map(|(table, _)| table.clone()).chain(lookups);
    let (holding, notices) = open(old, version, declared, OpenMode::ReadOnly)?.read(|store| {
        let mut holding = Vec::new();
        let mut notices = Vec::new();
        for (table, column) in &tables {
            let rows = digested_rows(store, &table.name, column)?;
            if !rows.is_empty() {
                notices.extend(set_aside_notices(store, table, column, &rows)?);
                holding.push(table.name.clone());
            }
        }
        Ok((holding, notices))
    })?;
    if holding.is_empty() {
        return Ok((None, notices));
    }
    tables.retain(|(table, _)| holding.contains(&table.name));
    let written = tables.iter().map(|(table, _)| table.clone());
    let db = open(old, version, written, OpenMode::Write)?;
    db.write(|store| tables.iter().try_for_each(|(table, column)| replace(store, table, column)))?;
    Ok((Some(db), notices))
}

fn rewrite_unfinished(old: &Path, version: i32) -> Result<bool, DbError> {
    let tables = schema(OpenMode::ReadOnly, version).tables.into_iter()
        .filter(|table| table.name == "env_digest_pending");
    Ok(open(old, version, tables, OpenMode::ReadOnly)?.read(env_digest_pending)?.is_some())
}

fn open(
    old: &Path, version: i32, tables: impl Iterator<Item = TableDeclaration>, mode: OpenMode,
) -> Result<Db, DbError> {
    Db::open(old, &SchemaDeclaration::new("ccjin", version, tables.collect()), mode)
}

fn replace(store: &dyn RowStore, table: &TableDeclaration, column: &str) -> Result<(), DbError> {
    let rows = digested_rows(store, &table.name, column)?;
    if table.primary_key.iter().any(|key| key == column) {
        for (old, _) in &rows {
            let same = table.primary_key.iter()
                .map(|key| StoragePredicate::Eq(Column::new(&table.name, key), old[key].clone())).collect();
            store.delete(&table.name, &StoragePredicate::And(same)).map_err(Db::kit)?;
        }
    }
    for (_, new) in rows {
        store.upsert(&table.name, new, &table.primary_key).map_err(Db::kit)?;
    }
    Ok(())
}
