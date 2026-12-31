use super::predicates::{all_eq, keys, values};
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError};
use cjin_store::Holder;

pub(super) fn record_holder(
    store: &dyn RowStore, holder: &Holder, listings: &std::collections::BTreeSet<String>,
) -> Result<(), DbError> {
    let folder = holder.folder.to_string_lossy();
    let key = keys(&["holder", "name", "what", "id"]);
    for (kind, name) in std::iter::once(("folder", folder.as_ref()))
        .chain(holder.commit.as_deref().map(|commit| ("commit", commit)))
    {
        let owner = [("holder", kind), ("name", name)];
        store.delete("holds", &all_eq("holds", &owner)).map_err(Db::kit)?;
        for (what, id) in holder.results.iter().map(|id| ("result", id))
            .chain(holder.receipts.iter().map(|id| ("receipt", id)))
            .chain(listings.iter().map(|id| ("inventory", id)))
        {
            let row = values(&[owner[0], owner[1], ("what", what), ("id", id)], &[]);
            store.upsert("holds", row, &key).map_err(Db::kit)?;
        }
    }
    Ok(())
}
