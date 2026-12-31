use super::inputs::{among_ints, CHUNK};
use super::predicates::{eq, keys, values};
use super::{settled::settled, SETTLED};
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore, StoragePredicate, TypedValue};
use ccsrv_db::{text_of, Db, DbError};
use cjin_store::{decided_outcome, output_cut, SKIPPED};
use std::time::{Duration, Instant};

pub(super) fn settle_pass(db: &Db, limit: Option<Duration>) -> Result<bool, DbError> {
    let start = Instant::now();
    while !db.write(batch)? {
        if limit.is_some_and(|budget| start.elapsed() >= budget) {
            return Ok(false);
        }
    }
    Ok(true)
}

fn batch(store: &dyn RowStore) -> Result<bool, DbError> {
    if settled(store)? {
        return Ok(true);
    }
    let slot = among_ints("prune_cursor", "slot", &[SETTLED]);
    let cursor = store.query("prune_cursor", Some(&slot), &[], Some(1), None).map_err(Db::kit)?;
    let mut terms = vec![eq("observations", "outcome", "error")];
    if let Some(row) = cursor.first() {
        terms.push(StoragePredicate::Gt(Column::new("observations", "id"), TypedValue::Text(text_of(row, "cursor"))));
    }
    let order = [OrderClause::ascending(Column::new("observations", "id"))];
    let rows = store.query_projected(
        "observations", &["id"], Some(&StoragePredicate::And(terms)), &order, Some(CHUNK), None,
    ).map_err(Db::kit)?;
    for row in &rows {
        settle_error(store, &text_of(row, "id"))?;
    }
    if rows.len() < CHUNK {
        store.upsert("call_ids", values(&[], &[("slot", SETTLED), ("last", SETTLED)]), &keys(&["slot"])).map_err(Db::kit)?;
        store.delete("prune_cursor", &slot).map_err(Db::kit)?;
        return Ok(true);
    }
    let next = values(&[("cursor", &text_of(&rows[CHUNK - 1], "id"))], &[("slot", SETTLED)]);
    store.upsert("prune_cursor", next, &keys(&["slot"])).map_err(Db::kit)?;
    Ok(false)
}

fn settle_error(store: &dyn RowStore, id: &str) -> Result<(), DbError> {
    let which = eq("outputs", "id", id);
    let (rows, _) = store.query_skip_corrupt("outputs", Some(&which), &[], Some(1), None).map_err(Db::kit)?;
    let Some(TypedValue::Text(text)) = rows.first().and_then(|row| row.get("text")) else { return Ok(()) };
    if output_cut(text).is_none() && decided_outcome("error", text) == SKIPPED {
        store.update("observations", values(&[("outcome", SKIPPED)], &[]), &eq("observations", "id", id)).map_err(Db::kit)?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "settle_pass_tests.rs"]
mod tests;
