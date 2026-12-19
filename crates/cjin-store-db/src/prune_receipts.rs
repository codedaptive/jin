use super::delete_receipt::delete_receipt;
use super::inputs::{among, CHUNK};
use super::predicates::{all_eq, eq};
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{int_of, text_of, Db, DbError};
use cjin_store::{receipts_to_remove, HeldTest};
use std::collections::{BTreeSet, HashMap};

type Scopes = BTreeSet<(String, String)>;
type Released = HashMap<String, BTreeSet<String>>;

pub(super) fn prune_receipts(store: &dyn RowStore, node: &str, level: &str) -> Result<Released, DbError> {
    let mut pending = Scopes::from([(node.into(), level.into())]);
    let mut released = Released::new();
    while let Some((node, level)) = pending.pop_first() {
        prune_scope(store, &node, &level, &mut pending, &mut released)?;
    }
    Ok(released)
}

fn prune_scope(
    store: &dyn RowStore, node: &str, level: &str, pending: &mut Scopes, released: &mut Released,
) -> Result<(), DbError> {
    let scope = [("node", node), ("level", level)];
    let which = all_eq("receipt_states", &scope);
    let sequences: HashMap<_, _> = store.query("receipt_states", Some(&which), &[], None, None).map_err(Db::kit)?
        .iter().map(|row| (text_of(row, "id"), int_of(row, "sequence"))).collect();
    let which = all_eq("receipts", &scope);
    let rows = store.query("receipts", Some(&which), &[], None, None).map_err(Db::kit)?;
    let mut receipts = Vec::new();
    for row in &rows {
        let id = text_of(row, "id");
        let sequence = sequences.get(&id).ok_or_else(|| DbError::Backend(format!("missing receipt state {id}")))?;
        receipts.push((id, text_of(row, "code"), *sequence));
    }
    let candidates = receipts_to_remove(&receipts, &BTreeSet::new());
    let mut parents_first: Vec<_> = rows.iter().zip(receipts)
        .filter(|(_, (id, _, _))| candidates.contains(id)).collect();
    parents_first.sort_unstable_by_key(|(_, (_, _, sequence))| std::cmp::Reverse(*sequence));
    for (row, (id, _, _)) in parents_first {
        let which = eq("receipt_children", "child", &id);
        if !store.query("receipt_children", Some(&which), &[], Some(1), None).map_err(Db::kit)?.is_empty() {
            continue;
        }
        queue_children(store, &id, pending)?;
        delete_receipt(store, &id)?;
        if let Ok(entries) = serde_json::from_str::<Vec<HeldTest>>(&text_of(row, "tests")) {
            for entry in entries {
                released.entry(entry.test).or_default().insert(entry.result);
            }
        }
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
