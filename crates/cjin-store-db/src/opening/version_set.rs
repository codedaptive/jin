use crate::support::predicates::{all_eq, values};
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore};
use ccsrv_db::{int_of, Db, DbError};

pub(crate) fn version_set(store: &dyn RowStore, runner: &str, root: &str, tools: &[(String, String)]) -> Result<i64, DbError> {
    if tools.is_empty() {
        return Ok(0);
    }
    let mut sorted: Vec<_> = tools.iter().collect();
    sorted.sort_by(|a, b| a.0.cmp(&b.0));
    let tools = serde_json::to_string(&sorted).map_err(|e| DbError::Backend(e.to_string()))?;
    let fields = [("runner", runner), ("root", root), ("tools", tools.as_str())];
    let which = all_eq("version_sets", &fields);
    let found = store.query("version_sets", Some(&which), &[], Some(1), None).map_err(Db::kit)?;
    if let Some(row) = found.first() {
        return Ok(int_of(row, "id"));
    }
    let order = [OrderClause::descending(Column::new("version_sets", "id"))];
    let last = store.query("version_sets", None, &order, Some(1), None).map_err(Db::kit)?;
    let id = last.first().map_or(1, |row| int_of(row, "id") + 1);
    store.insert("version_sets", values(&fields, &[("id", id)])).map_err(Db::kit)?;
    Ok(id)
}
