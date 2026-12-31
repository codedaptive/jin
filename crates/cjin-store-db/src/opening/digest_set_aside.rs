use super::{digested_rows::digested_rows, env_digest_pending::env_digest_pending, schema::schema, value_tables::value_tables};
use crate::line::{create_store, holds_table};
use super::{open_error::open_error, schema_versions::ENV_DIGEST};
use crate::calls::unmet::Unmet;
use ccsrv_db::persistence_kit::{Column, RowStore, SchemaDeclaration, StoragePredicate, TableDeclaration};
use ccsrv_db::{Db, DbError, DbOptions, OpenMode};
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
    let (written, committed) = digest_values(old, version, &crate::db_options()?).map_err(open_error)?;
    notices.extend(committed);
    *set_aside = Some(SetAside { old: old.into(), new: new.into() });
    if let Some(db) = written {
        db.vacuum().map_err(open_error)?;
    }
    create_store(new)
}

fn digest_values(old: &Path, version: i32, options: &DbOptions) -> Result<(Option<Db>, Vec<Unmet>), DbError> {
    if version >= ENV_DIGEST && !rewrite_unfinished(old, version, options)? {
        return Ok((None, Vec::new()));
    }
    let mut tables = value_tables(version);
    let lookups = schema(OpenMode::ReadOnly, version).tables.into_iter()
        .filter(|table| matches!(table.name.as_str(), "input_members" | "input_links"));
    let declared = tables.iter().map(|(table, _)| table.clone()).chain(lookups);
    let (holding, notices) = open(old, version, declared, OpenMode::ReadOnly, options)?.read(|store| {
        let mut holding = Vec::new();
        let mut notices = Vec::new();
        for (table, column) in &tables {
            if !digested_rows(store, table, column, Some(&mut notices))?.is_empty() {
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
    let db = open(old, version, written, OpenMode::Write, options)?;
    db.write(|store| tables.iter().try_for_each(|(table, column)| replace(store, table, column)))?;
    Ok((Some(db), notices))
}

fn rewrite_unfinished(old: &Path, version: i32, options: &DbOptions) -> Result<bool, DbError> {
    let tables = schema(OpenMode::ReadOnly, version).tables.into_iter()
        .filter(|table| table.name == "env_digest_pending");
    Ok(open(old, version, tables, OpenMode::ReadOnly, options)?.read(env_digest_pending)?.is_some())
}

fn open(
    old: &Path, version: i32, tables: impl Iterator<Item = TableDeclaration>, mode: OpenMode, options: &DbOptions,
) -> Result<Db, DbError> {
    Db::open(old, &SchemaDeclaration::new("ccjin", version, tables.collect()), mode, options)
}

fn replace(store: &dyn RowStore, table: &TableDeclaration, column: &str) -> Result<(), DbError> {
    let rows = digested_rows(store, table, column, None)?;
    if table.primary_key.iter().any(|key| key == column) {
        for (old, _) in &rows {
            let same = table.primary_key.iter()
                .map(|key| StoragePredicate::Eq(Column::new(&table.name, key), old[key].clone())).collect();
            store.delete(&table.name, &StoragePredicate::And(same)).map_err(Db::kit)?;
        }
    }
    for (mut values, digest) in rows {
        values.insert(column.into(), digest);
        store.upsert(&table.name, values, &table.primary_key).map_err(Db::kit)?;
    }
    Ok(())
}
