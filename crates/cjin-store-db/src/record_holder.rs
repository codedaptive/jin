use super::predicates::{all_eq, keys, values};
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError};
use cjin_store::Holder;

pub(super) fn record_holder(store: &dyn RowStore, holder: &Holder) -> Result<(), DbError> {
    let folder = holder.folder.to_string_lossy();
    let key = keys(&["holder", "name", "what", "id"]);
    for (kind, name) in std::iter::once(("folder", folder.as_ref()))
        .chain(holder.commit.as_deref().map(|commit| ("commit", commit)))
    {
        let owner = [("holder", kind), ("name", name)];
        store.delete("holds", &all_eq("holds", &owner)).map_err(Db::kit)?;
        for (what, ids) in [("result", &holder.results), ("receipt", &holder.receipts)] {
            for id in ids {
                let row = values(&[owner[0], owner[1], ("what", what), ("id", id)], &[]);
                store.upsert("holds", row, &key).map_err(Db::kit)?;
            }
        }
    }
    Ok(())
}
