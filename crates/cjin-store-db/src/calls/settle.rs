use super::hold_items::hold_items;
use super::hold_row::hold_row;
use super::readable_call::TypedRow;
use super::unmet::Unmet;
use super::unread_hold::unread_hold;
use crate::support::predicates::all_eq;
use ccsrv_db::persistence_kit::{RowStore, StorageRow};
use ccsrv_db::{Db, DbError};
use cjin_store::{known_commit, Holder};

pub(super) fn settle(
    store: &dyn RowStore, holder: &Holder, order: (i64, u32, i64), unread: &mut Vec<Unmet>,
) -> Result<(), DbError> {
    let settled = serde_json::to_string(&order).map_err(|e| DbError::Backend(e.to_string()))?;
    let folder = holder.folder.to_string_lossy();
    for (kind, name) in std::iter::once(("folder", folder.as_ref()))
        .chain(known_commit(holder.commit.as_deref()).map(|commit| ("commit", commit)))
    {
        let owner = [("holder", kind), ("name", name)];
        let which = all_eq("holds", &[owner[0], owner[1], ("what", "settled")]);
        let found = store.query("holds", Some(&which), &[], Some(1), None).map_err(Db::kit)?;
        if found.first().and_then(|row| settled_order(row, unread)).is_some_and(|last| last > order) {
            continue;
        }
        store.delete("holds", &all_eq("holds", &owner)).map_err(Db::kit)?;
        hold_items(store, kind, name, &holder.results, &holder.receipts, &holder.listings, unread)?;
        hold_row(store, kind, name, "settled", &settled, unread)?;
    }
    Ok(())
}

fn settled_order(row: &StorageRow, unread: &mut Vec<Unmet>) -> Option<(i64, u32, i64)> {
    row.text_in("id", "order")
        .and_then(|id| serde_json::from_str(id).map_err(|_| "its order cannot be read".to_owned()))
        .map_err(|reason| unread.push(unread_hold(row, &reason)))
        .ok()
}

#[cfg(test)]
#[path = "settle_tests.rs"]
mod tests;
