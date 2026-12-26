use super::inputs::{among, CHUNK};
use super::live_holders::LiveHolders;
use super::predicates::eq;
use super::unread_hold::unread_hold;
use super::unmet::Unmet;
use ccsrv_db::persistence_kit::{RowStore, StoragePredicate, TypedValue::Text};
use ccsrv_db::{text_of, Db, DbError};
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
            let named = matches!(row.get("name"), Some(Text(_)));
            let names = match text_of(&row, "holder").as_str() {
                "folder" if named => &holders.folders,
                "commit" if named => &holders.commits,
                "call" if named => &holders.calls,
                "call" => {
                    unread.push(unread_hold(&row, "its call cannot be read"));
                    continue;
                }
                "doomed" => continue,
                _ => {
                    unread.push(unread_hold(&row, "its holder cannot be read"));
                    continue;
                }
            };
            if names.contains(&text_of(&row, "name")) {
                live.insert(text_of(&row, "id"));
            }
        }
    }
    Ok(live)
}
