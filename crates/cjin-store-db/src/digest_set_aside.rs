use super::{digested_rows::digested_rows, open_at::open_at, open_error, value_tables::value_tables};
use ccsrv_db::persistence_kit::{Column, RowStore, SchemaDeclaration, StoragePredicate, TableDeclaration};
use ccsrv_db::{Db, DbError, OpenMode};
use cjin_store::{OpenError, SetAside};
use std::fs::File;
use std::path::Path;

pub(super) fn digest_set_aside(
    old: &Path, version: i32, new: &Path, set_aside: &mut Option<SetAside>,
) -> Result<(), OpenError> {
    let lock_path = old.with_extension("set-aside-lock");
    let unreadable = |e: std::io::Error| OpenError::Unreadable(format!("{}: {e}", lock_path.display()));
    let file = File::options().create(true).write(true).truncate(false).open(&lock_path).map_err(unreadable)?;
    file.lock().map_err(unreadable)?;
    if std::fs::symlink_metadata(new).is_ok() {
        return Ok(());
    }
    let written = digest_values(old, version).map_err(open_error)?;
    *set_aside = Some(SetAside { old: old.into(), new: new.into() });
    if let Some(db) = written {
        db.vacuum().map_err(open_error)?;
    }
    drop(open_at(new, None, OpenMode::Write)?);
    Ok(())
}

fn digest_values(old: &Path, version: i32) -> Result<Option<Db>, DbError> {
    let mut tables = value_tables(version);
    let holding = open(old, version, &tables, OpenMode::ReadOnly)?.read(|store| {
        let mut holding = Vec::new();
        for (table, column) in &tables {
            if !digested_rows(store, &table.name, column)?.is_empty() {
                holding.push(table.name.clone());
            }
        }
        Ok(holding)
    })?;
    if holding.is_empty() {
        return Ok(None);
    }
    tables.retain(|(table, _)| holding.contains(&table.name));
    let db = open(old, version, &tables, OpenMode::Write)?;
    db.write(|store| tables.iter().try_for_each(|(table, column)| replace(store, table, column)))?;
    Ok(Some(db))
}

fn open(old: &Path, version: i32, tables: &[(TableDeclaration, &str)], mode: OpenMode) -> Result<Db, DbError> {
    let tables = tables.iter().map(|(table, _)| table.clone()).collect();
    Db::open(old, &SchemaDeclaration::new("ccjin", version, tables), mode)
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
