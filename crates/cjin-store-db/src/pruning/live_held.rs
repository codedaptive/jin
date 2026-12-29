use crate::support::among::among;
use crate::support::chunk::CHUNK;
use crate::calls::live_holders::LiveHolders;
use crate::support::predicates::eq;
use crate::calls::readable_call::TypedRow;
use crate::calls::unread_hold::unread_hold;
use crate::calls::unmet::Unmet;
use ccsrv_db::persistence_kit::{RowStore, StoragePredicate, StorageRow};
use ccsrv_db::{Db, DbError};
use std::collections::BTreeSet;

pub(super) fn live_held(
    store: &dyn RowStore, what: &str, ids: &[&str], holders: &LiveHolders, unread: &mut Vec<Unmet>,
) -> Result<BTreeSet<String>, DbError> {
    let mut live = BTreeSet::new();
    if holders.folders.is_empty() && holders.commits.is_empty() && holders.calls.is_empty() {
        return Ok(live);
    }
    for chunk in ids.chunks(CHUNK) {
        let which = StoragePredicate::And(vec![eq("holds", "what", what), among("holds", "id", chunk)]);
        for row in store.query("holds", Some(&which), &[], None, None).map_err(Db::kit)? {
            match live_id(&row, holders) {
                Ok(Some(id)) => { live.insert(id.to_owned()); }
                Ok(None) => continue,
                Err(reason) => unread.push(unread_hold(&row, reason)),
            }
        }
    }
    Ok(live)
}

fn live_id<'a>(row: &'a StorageRow, holders: &LiveHolders) -> Result<Option<&'a str>, &'static str> {
    let held = match (row.text_in("holder", "holder"), row.text_in("name", "name")) {
        (Ok("folder"), Ok(name)) => holders.folders.contains(name),
        (Ok("commit"), Ok(name)) => holders.commits.contains(name),
        (Ok("call"), Ok(name)) => holders.calls.contains(name),
        (Ok("call"), Err(_)) => return Err("its call cannot be read"),
        (Ok("doomed"), _) => false,
        _ => return Err("its holder cannot be read"),
    };
    if !held { return Ok(None); }
    row.text_in("id", "id").map(Some).map_err(|_| "its id cannot be read")
}

#[cfg(test)]
#[path = "live_held_tests.rs"]
mod tests;
