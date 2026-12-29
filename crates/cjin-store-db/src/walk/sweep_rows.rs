use crate::support::among_ints::among_ints;
use crate::support::chunk::CHUNK;
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore, StoragePredicate, TypedValue};
use ccsrv_db::{int_of, Db, DbError};
use std::collections::HashSet;

pub(super) fn sweep_rows(store: &dyn RowStore, after: &[String]) -> Result<Option<Vec<String>>, DbError> {
    let position = Column::new("input_rows", "position");
    let which = after.first().and_then(|s| s.parse().ok())
        .map(|last| StoragePredicate::Gt(position.clone(), TypedValue::Int(last)));
    let order = [OrderClause::ascending(position)];
    let rows = store.query_projected("input_rows", &["position"], which.as_ref(), &order, Some(CHUNK), None).map_err(Db::kit)?;
    let mut ids: Vec<_> = rows.iter().map(|r| int_of(r, "position")).collect();
    let Some(last) = ids.last() else { return Ok(None) };
    let next = (ids.len() == CHUNK).then(|| vec![last.to_string()]);
    let members = among_ints("input_members", "position", &ids);
    let held: HashSet<_> = store.query_projected("input_members", &["position"], Some(&members), &[], None, None)
        .map_err(Db::kit)?.iter().map(|r| int_of(r, "position")).collect();
    ids.retain(|id| !held.contains(id));
    if !ids.is_empty() {
        store.delete("input_rows", &among_ints("input_rows", "position", &ids)).map_err(Db::kit)?;
    }
    Ok(next)
}
