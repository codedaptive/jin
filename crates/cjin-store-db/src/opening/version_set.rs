use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::{unread_stored, Unmet, LEFT_AS_IT_IS};
use crate::support::chunk::CHUNK;
use crate::support::predicates::{all_eq, values};
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore, StoragePredicate};
use ccsrv_db::{Db, DbError};

pub(crate) fn version_set(
    store: &dyn RowStore, runner: &str, root: &str, tools: &[(String, String)], unread: &mut Vec<Unmet>,
) -> Result<i64, DbError> {
    if runner.is_empty() || tools.is_empty() {
        return Ok(0);
    }
    let mut sorted: Vec<_> = tools.iter().collect();
    sorted.sort_by(|a, b| a.0.cmp(&b.0));
    let tools = serde_json::to_string(&sorted).map_err(|e| DbError::Backend(e.to_string()))?;
    let fields = [("runner", runner), ("root", root), ("tools", tools.as_str())];
    let which = all_eq("version_sets", &fields);
    if let Some(id) = highest_readable_id(store, Some(&which), unread)? {
        return Ok(id);
    }
    let last = highest_readable_id(store, None, unread)?.unwrap_or(0);
    let id = last.checked_add(1).ok_or_else(|| DbError::Backend("no version set id remains".into()))?;
    store.insert("version_sets", values(&fields, &[("id", id)])).map_err(Db::kit)?;
    Ok(id)
}

fn highest_readable_id(
    store: &dyn RowStore, which: Option<&StoragePredicate>, unread: &mut Vec<Unmet>,
) -> Result<Option<i64>, DbError> {
    let order = [OrderClause::descending(Column::new("version_sets", "id"))];
    let (mut offset, mut limit) = (0, 1);
    loop {
        let rows = store.query_projected("version_sets", &["id"], which, &order, Some(limit), Some(offset)).map_err(Db::kit)?;
        for row in &rows {
            match row.int_in("id", "id") {
                Ok(id) => return Ok(Some(id)),
                Err(reason) => unread.push(unread_stored(
                    "version_sets", vec![row.get("id").cloned()], "the store's version sets", LEFT_AS_IT_IS, &reason,
                )),
            }
        }
        if rows.len() < limit {
            return Ok(None);
        }
        offset += limit;
        limit = CHUNK;
    }
}
