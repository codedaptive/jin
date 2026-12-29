use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::{unread_stored, Unmet, LEFT_AS_IT_IS};
use crate::support::among_ints::among_ints;
use crate::support::chunk::CHUNK;
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore};
use ccsrv_db::{Db, DbError};

pub(super) fn sweep_blocks(
    store: &dyn RowStore, after: &[String], unread: &mut Vec<Unmet>,
) -> Result<Option<Vec<String>>, DbError> {
    const TABLE: &str = "input_blocks";
    let kept: usize = after.first().and_then(|s| s.parse().ok()).unwrap_or(0);
    let order = [OrderClause::ascending(Column::new(TABLE, "id"))];
    let rows = store.query_projected(TABLE, &["id"], None, &order, Some(CHUNK), Some(kept)).map_err(Db::kit)?;
    let mut ids = Vec::with_capacity(rows.len());
    for row in &rows {
        match row.number_in("id", "id") {
            Ok(id) => ids.push(id),
            Err(reason) => {
                let identity = vec![row.get("id").cloned()];
                unread.push(unread_stored(TABLE, identity, "the store's input blocks", LEFT_AS_IT_IS, &reason));
            }
        }
    }
    if !ids.is_empty() {
        store.delete(TABLE, &among_ints(TABLE, "id", &ids)).map_err(Db::kit)?;
    }
    Ok((rows.len() == CHUNK).then(|| vec![(kept + rows.len() - ids.len()).to_string()]))
}
