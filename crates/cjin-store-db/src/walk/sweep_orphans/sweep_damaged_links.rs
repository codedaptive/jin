use super::{remove_link, unreadable};
use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::Unmet;
use crate::support::chunk::CHUNK;
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore, StorageRow};
use ccsrv_db::{Db, DbError};

const TABLE: &str = "input_links";
const KEY: [&str; 3] = ["scope", "owner", "key"];
const COLUMNS: [&str; 4] = ["digest", "scope", "owner", "key"];

pub(super) fn sweep_damaged_links(
    store: &dyn RowStore, kept: usize, unread: &mut Vec<Unmet>,
) -> Result<Option<usize>, DbError> {
    let which = unreadable(Column::new(TABLE, "scope"));
    let scopes = store.query_projected(TABLE, &COLUMNS, Some(&which), &[], Some(CHUNK), None).map_err(Db::kit)?;
    if !scopes.is_empty() {
        remove_damaged(store, &scopes, unread)?;
        return Ok(Some(kept));
    }
    let order = KEY.map(|column| OrderClause::ascending(Column::new(TABLE, column)));
    let rows = store.query_projected(TABLE, &COLUMNS, None, &order, Some(CHUNK), Some(kept)).map_err(Db::kit)?;
    let removed = remove_damaged(store, &rows, unread)?;
    Ok((rows.len() == CHUNK).then(|| kept + rows.len() - removed))
}

fn remove_damaged(store: &dyn RowStore, rows: &[StorageRow], unread: &mut Vec<Unmet>) -> Result<usize, DbError> {
    let mut removed = 0;
    for row in rows {
        let reasons: Vec<_> = KEY.iter().filter_map(|column| row.text_in(column, column).err()).collect();
        if !reasons.is_empty() {
            remove_link(store, row, &reasons.join("; "), unread)?;
            removed += 1;
        }
    }
    Ok(removed)
}
