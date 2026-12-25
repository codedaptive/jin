use super::inputs::{among, CHUNK};
use super::live_holders::LiveHolders;
use super::predicates::eq;
use ccsrv_db::persistence_kit::{RowStore, StoragePredicate};
use ccsrv_db::{text_of, Db, DbError};
use std::collections::BTreeSet;

pub(super) fn live_held(
    store: &dyn RowStore, what: &str, ids: &[&str], holders: &LiveHolders,
) -> Result<BTreeSet<String>, DbError> {
    let mut live = BTreeSet::new();
    if holders.folders.is_empty() && holders.commits.is_empty() && holders.calls.is_empty() {
        return Ok(live);
    }
    for chunk in ids.chunks(CHUNK) {
        let which = StoragePredicate::And(vec![eq("holds", "what", what), among("holds", "id", chunk)]);
        for row in store.query("holds", Some(&which), &[], None, None).map_err(Db::kit)? {
            let names = match text_of(&row, "holder").as_str() {
                "folder" => &holders.folders,
                "commit" => &holders.commits,
                "call" => &holders.calls,
                _ => continue,
            };
            if names.contains(&text_of(&row, "name")) {
                live.insert(text_of(&row, "id"));
            }
        }
    }
    Ok(live)
}
