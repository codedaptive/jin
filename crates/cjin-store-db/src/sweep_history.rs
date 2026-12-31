use super::inputs::{among, CHUNK};
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore, StoragePredicate, TypedValue};
use ccsrv_db::{text_of, Db, DbError};
use cjin_store::KEPT_CALLS;

pub(super) fn sweep_history(store: &dyn RowStore, _after: &[String]) -> Result<Option<Vec<String>>, DbError> {
    let id = Column::new("invocations", "id");
    let order = [OrderClause::descending(id.clone())];
    let calls = store.query_projected("invocations", &["id"], None, &order, Some(KEPT_CALLS), None).map_err(Db::kit)?;
    let Some(oldest) = calls.last() else { return Ok(None) };
    let first = text_of(oldest, "id");
    let cutoff = first.split_once('-').and_then(|(time, _)| u128::from_str_radix(time, 16).ok())
        .and_then(|nanos| i64::try_from(nanos / 1_000_000).ok());
    store.delete("invocations", &StoragePredicate::Lt(id, TypedValue::Text(first))).map_err(Db::kit)?;
    let Some(ms) = cutoff else { return Ok(None) };
    let older = StoragePredicate::Lt(Column::new("findings", "time"), TypedValue::Int(ms));
    let rows = store.query_projected("findings", &["id"], Some(&older), &[], None, None).map_err(Db::kit)?;
    let events: Vec<_> = rows.iter().map(|row| text_of(row, "id")).filter(|id| id.contains('-')).collect();
    for chunk in events.chunks(CHUNK) {
        let ids: Vec<_> = chunk.iter().map(String::as_str).collect();
        store.delete("findings", &among("findings", "id", &ids)).map_err(Db::kit)?;
    }
    Ok(None)
}
