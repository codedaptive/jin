use super::remove_standing_on::standing_links::standing_links;
use crate::calls::live_holders::LiveHolders;
use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::Unmet;
use crate::calls::unread_receipt::unread_receipt;
use crate::reads::delete_receipt::delete_receipt;
use crate::support::among::among;
use crate::support::chunk::CHUNK;
use ccsrv_db::persistence_kit::{Column, RowStore, StoragePredicate, StorageRow, TypedValue};
use ccsrv_db::{Db, DbError};
use receipt_candidates::receipt_candidates;
use std::collections::BTreeSet;

#[path = "receipt_candidates.rs"]
mod receipt_candidates;

type Scopes = BTreeSet<(String, String)>;

pub(crate) fn prune_receipts(
    store: &dyn RowStore, node: &str, level: &str, holders: &LiveHolders,
    tally: &mut crate::walk::Tally, unread: &mut Vec<Unmet>,
) -> Result<(), DbError> {
    let mut pending = Scopes::from([(node.into(), level.into())]);
    while let Some((node, level)) = pending.pop_first() {
        let scope = [("node", node.as_str()), ("level", level.as_str())];
        for id in receipt_candidates(store, &scope, holders, unread)? {
            match &id {
                TypedValue::Text(text) if !standing_links(store, "receipt_children", "child", text, unread)?.is_empty() => continue,
                _ => queue_children(store, &id, &mut pending, unread)?,
            }
            match id {
                TypedValue::Text(text) => {
                    delete_receipt(store, &text)?;
                    tally.receipts += 1;
                }
                raw => tally.receipts += u64::from(remove_unreadable_id(store, &raw)?),
            }
        }
    }
    Ok(())
}

fn remove_unreadable_id(store: &dyn RowStore, id: &TypedValue) -> Result<bool, DbError> {
    let exact = |table, column| StoragePredicate::Eq(Column::new(table, column), id.clone());
    for (table, column) in [
        ("receipt_states", "id"), ("receipt_tests", "receipt"), ("receipt_children", "receipt"),
        ("receipt_children", "child"), ("receipt_caller_env", "receipt"),
    ] {
        store.delete(table, &exact(table, column)).map_err(Db::kit)?;
    }
    Ok(store.delete("receipts", &exact("receipts", "id")).map_err(Db::kit)? != 0)
}

fn queue_children(
    store: &dyn RowStore, id: &TypedValue, pending: &mut Scopes, unread: &mut Vec<Unmet>,
) -> Result<(), DbError> {
    let which = StoragePredicate::Eq(Column::new("receipt_children", "receipt"), id.clone());
    let links = store.query("receipt_children", Some(&which), &[], None, None).map_err(Db::kit)?;
    let mut ids = Vec::new();
    for link in &links {
        match link.text_in("child", "id") {
            Ok(child) => ids.push(child),
            Err(reason) => unread.push(unread_receipt(link, "child", &reason)),
        }
    }
    for chunk in ids.chunks(CHUNK) {
        let mut missing: BTreeSet<_> = chunk.iter().copied().collect();
        for table in ["receipt_states", "receipts"] {
            if missing.is_empty() { break; }
            let which = among(table, "id", &missing.iter().copied().collect::<Vec<_>>());
            for row in store.query(table, Some(&which), &[], None, None).map_err(Db::kit)? {
                let Some(scope) = child_scope(&row, unread) else { continue };
                pending.insert(scope);
                if let Some(TypedValue::Text(child)) = row.get("id") { missing.remove(child.as_str()); }
            }
        }
    }
    Ok(())
}

fn child_scope(row: &StorageRow, unread: &mut Vec<Unmet>) -> Option<(String, String)> {
    match (row.text_in("node", "node"), row.text_in("level", "level")) {
        (Ok(node), Ok(level)) => Some((node.into(), level.into())),
        (node, level) => {
            for reason in [node.err(), level.err()].into_iter().flatten() {
                unread.push(unread_receipt(row, "id", &reason));
            }
            None
        }
    }
}

#[cfg(test)]
#[path = "prune_receipts_tests.rs"]
mod tests;
