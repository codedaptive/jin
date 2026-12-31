use crate::calls::readable_call::TypedRow;
use crate::calls::row_match::row_match;
use crate::calls::unmet::{unread_stored, Unmet, PRUNE_REMOVED};
use crate::reads::list_cell::list_cell;
use crate::support::chunk::CHUNK;
use crate::support::owner_words::owner_words;
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore, StoragePredicate::Gt, StorageRow, TypedValue::Text};
use ccsrv_db::{Db, DbError};

const TABLE: &str = "build_writes";

pub(super) fn sweep_build_writes(
    store: &dyn RowStore, after: &[String], unread: &mut Vec<Unmet>,
) -> Result<Option<Vec<String>>, DbError> {
    let unit = Column::new(TABLE, "unit");
    let seek = after.first().map(|last| Gt(unit.clone(), Text(last.clone())));
    let order = [OrderClause::ascending(unit)];
    let rows = store.query(TABLE, seek.as_ref(), &order, Some(CHUNK), None).map_err(Db::kit)?;
    for row in &rows {
        if let Some(finding) = damage(row) {
            store.delete(TABLE, &row_match(TABLE, row)).map_err(Db::kit)?;
            unread.push(finding);
        }
    }
    Ok(resume(&rows, after))
}

fn resume(rows: &[StorageRow], after: &[String]) -> Option<Vec<String>> {
    if rows.len() < CHUNK { return None; }
    let last = rows.iter().rev().find_map(|row| match row.get("unit") {
        Some(Text(unit)) => Some(unit),
        _ => None,
    });
    Some(last.or(after.first()).cloned().into_iter().collect())
}

fn damage(row: &StorageRow) -> Option<Unmet> {
    let unit = row.text_in("unit", "unit");
    let files = list_cell(row, "files", "files", |text| serde_json::from_str::<Vec<String>>(text));
    if unit.is_ok() && files.is_ok() { return None; }
    let owner = match &unit {
        Ok(name) => owner_words(TABLE, name),
        Err(_) => "the store's build writes".into(),
    };
    let reasons = [unit.err(), files.err()].into_iter().flatten().collect::<Vec<_>>();
    Some(unread_stored(TABLE, vec![row.get("unit").cloned()], &owner, PRUNE_REMOVED, &reasons.join("; ")))
}

#[cfg(test)]
#[path = "sweep_build_writes_tests.rs"]
mod tests;
