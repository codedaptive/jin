use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::{unread_stored, Unmet, MISSING};
use crate::calls::unread_hold::unread_hold;
use crate::support::chunk::CHUNK;
use crate::support::predicates::eq;
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore, StorageRow};
use ccsrv_db::{Db, DbError};

pub(crate) fn next_serial(store: &dyn RowStore, tables: &[&str], unread: &mut Vec<Unmet>) -> Result<i64, DbError> {
    let mut last = 0;
    for &table in tables {
        last = highest_readable(store, table, unread)?.map_or(last, |serial| last.max(serial));
    }
    last.checked_add(1).ok_or_else(|| DbError::Backend("no serial remains".into()))
}

fn highest_readable(store: &dyn RowStore, table: &str, unread: &mut Vec<Unmet>) -> Result<Option<i64>, DbError> {
    let order = [OrderClause::descending(Column::new(table, "serial"))];
    let columns = named_columns(table);
    let (mut offset, mut limit) = (0, 1);
    loop {
        let rows = store.query_projected(table, columns, None, &order, Some(limit), Some(offset)).map_err(Db::kit)?;
        for row in &rows {
            match row.int_in("serial", "serial") {
                Ok(serial) => return Ok(Some(serial)),
                Err(reason) => unread.push(unread_serial(store, table, row, &reason)?),
            }
        }
        if rows.len() < limit {
            return Ok(None);
        }
        offset += limit;
        limit = CHUNK;
    }
}

fn named_columns(table: &str) -> &'static [&'static str] {
    match table {
        "file_times" => &["id", "source", "file", "serial"],
        "holds" => &["holder", "name", "what", "id", "serial"],
        "observations" => &["id", "test", "serial"],
        _ => &["id", "serial"],
    }
}

fn unread_serial(store: &dyn RowStore, table: &str, row: &StorageRow, reason: &str) -> Result<Unmet, DbError> {
    if table == "file_times" {
        return Ok(crate::support::file_time_row::FileTimeRow::damage(row, MISSING, reason));
    }
    if table == "holds" {
        return Ok(unread_hold(row, reason));
    }
    let owner = owner_of(store, row)?;
    Ok(unread_stored(table, vec![row.get("id").cloned()], &owner, MISSING, reason))
}

fn owner_of(store: &dyn RowStore, row: &StorageRow) -> Result<String, DbError> {
    if let Ok(test) = row.text_in("test", "test") {
        return Ok(test.to_owned());
    }
    let found = match row.text_in("id", "id") {
        Ok(id) => {
            let which = eq("observations", "id", id);
            store.query_projected("observations", &["test"], Some(&which), &[], Some(1), None).map_err(Db::kit)?
        }
        Err(_) => Vec::new(),
    };
    let test = found.first().and_then(|observation| observation.text_in("test", "test").ok());
    Ok(test.unwrap_or("the store's results").to_owned())
}

#[cfg(test)]
#[path = "next_serial_tests.rs"]
mod tests;
