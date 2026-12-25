use super::hold_items::hold_items;
use super::hold_row::hold_row;
use super::predicates::all_eq;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{text_of, Db, DbError};
use cjin_store::{known_commit, Holder};

pub(super) fn settle(store: &dyn RowStore, holder: &Holder, order: (i64, u32, i64)) -> Result<(), DbError> {
    let settled = serde_json::to_string(&order).map_err(|e| DbError::Backend(e.to_string()))?;
    let folder = holder.folder.to_string_lossy();
    for (kind, name) in std::iter::once(("folder", folder.as_ref()))
        .chain(known_commit(holder.commit.as_deref()).map(|commit| ("commit", commit)))
    {
        let owner = [("holder", kind), ("name", name)];
        let which = all_eq("holds", &[owner[0], owner[1], ("what", "settled")]);
        let found = store.query("holds", Some(&which), &[], Some(1), None).map_err(Db::kit)?;
        let last = found.first().and_then(|row| serde_json::from_str::<(i64, u32, i64)>(&text_of(row, "id")).ok());
        if last.is_some_and(|last| last > order) {
            continue;
        }
        store.delete("holds", &all_eq("holds", &owner)).map_err(Db::kit)?;
        hold_items(store, kind, name, &holder.results, &holder.receipts, &holder.listings)?;
        hold_row(store, kind, name, "settled", &settled)?;
    }
    Ok(())
}
