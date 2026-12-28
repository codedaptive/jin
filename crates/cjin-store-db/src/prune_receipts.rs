use super::delete_receipt::delete_receipt;
use super::inputs::{among, CHUNK};
use super::live_holders::LiveHolders;
use super::predicates::{all_eq, eq};
use super::standing::standing;
use super::unmet::Unmet;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{int_of, text_of, Db, DbError};
use cjin_store::receipts_to_remove;
use std::collections::{BTreeSet, HashMap};

type Scopes = BTreeSet<(String, String)>;

pub(super) fn prune_receipts(
    store: &dyn RowStore, node: &str, level: &str, holders: &LiveHolders,
    tally: &mut super::walk::Tally, unread: &mut Vec<Unmet>,
) -> Result<(), DbError> {
    let mut pending = Scopes::from([(node.into(), level.into())]);
    while let Some((node, level)) = pending.pop_first() {
        prune_scope(store, &node, &level, &mut pending, holders, tally, unread)?;
    }
    Ok(())
}

fn prune_scope(
    store: &dyn RowStore, node: &str, level: &str, pending: &mut Scopes,
    holders: &LiveHolders,
    tally: &mut super::walk::Tally, unread: &mut Vec<Unmet>,
) -> Result<(), DbError> {
    let scope = [("node", node), ("level", level)];
    let which = all_eq("receipt_states", &scope);
    let sequences: HashMap<_, _> = store.query("receipt_states", Some(&which), &[], None, None).map_err(Db::kit)?
        .iter().map(|row| (text_of(row, "id"), int_of(row, "sequence"))).collect();
    let which = standing(store, "receipts", "id", all_eq("receipts", &scope), unread)?;
    let rows = store.query("receipts", Some(&which), &[], None, None).map_err(Db::kit)?;
    let mut receipts: Vec<_> = rows.iter().filter_map(|row| {
        let id = text_of(row, "id");
        let sequence = *sequences.get(&id)?;
        Some((id, text_of(row, "code"), sequence))
    }).collect();
    let ids: Vec<_> = receipts.iter().map(|(id, _, _)| id.as_str()).collect();
    let live = super::live_held::live_held(store, "receipt", &ids, holders, unread)?;
    let candidates = receipts_to_remove(&receipts, &live);
    receipts.retain(|(id, _, _)| candidates.contains(id));
    receipts.sort_unstable_by_key(|(_, _, sequence)| std::cmp::Reverse(*sequence));
    for (id, _, _) in receipts {
        let which = standing(store, "receipt_children", "receipt", eq("receipt_children", "child", &id), unread)?;
        if !store.query("receipt_children", Some(&which), &[], Some(1), None).map_err(Db::kit)?.is_empty() {
            continue;
        }
        queue_children(store, &id, pending)?;
        delete_receipt(store, &id)?;
        tally.receipts += 1;
    }
    Ok(())
}

fn queue_children(store: &dyn RowStore, id: &str, pending: &mut Scopes) -> Result<(), DbError> {
    let which = eq("receipt_children", "receipt", id);
    let links = store.query("receipt_children", Some(&which), &[], None, None).map_err(Db::kit)?;
    for chunk in links.chunks(CHUNK) {
        let ids: Vec<_> = chunk.iter().map(|row| text_of(row, "child")).collect();
        let ids: Vec<_> = ids.iter().map(String::as_str).collect();
        let which = among("receipt_states", "id", &ids);
        for row in store.query("receipt_states", Some(&which), &[], None, None).map_err(Db::kit)? {
            pending.insert((text_of(&row, "node"), text_of(&row, "level")));
        }
    }
    Ok(())
}
