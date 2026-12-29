use super::super::live_held::live_held;
use crate::calls::live_holders::LiveHolders;
use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::Unmet;
use crate::calls::unread_receipt::unread_receipt;
use crate::reads::normalize_caller_env::normalize_caller_env;
use crate::reads::receipt_of::receipt_of;
use crate::reads::standing::standing;
use crate::support::predicates::{all_eq, eq};
use crate::Database;
use ccsrv_db::persistence_kit::{RowStore, StorageRow, TypedValue};
use ccsrv_db::{Db, DbError};
use cjin_store::receipts_to_remove;
use std::collections::BTreeMap;

pub(super) fn receipt_candidates(
    store: &dyn RowStore, scope: &[(&str, &str)], holders: &LiveHolders, unread: &mut Vec<Unmet>,
) -> Result<Vec<TypedValue>, DbError> {
    let mut candidates = Vec::new();
    let rows = scoped(store, "receipts", scope, &mut candidates, unread)?;
    let mut states = scoped(store, "receipt_states", scope, &mut candidates, unread)?;
    let mut ranked = Vec::new();
    let mut damaged = Vec::new();
    for (id, row) in rows {
        let paired = states.remove(&id);
        let same_scope = paired.is_some();
        let state = match paired {
            Some(state) => Some(state),
            None => by_id(store, "receipt_states", &id)?,
        };
        match judge(store, &id, &row, state.as_ref(), unread)? {
            Ok((code, sequence)) if same_scope => ranked.push((id, code, sequence)),
            Ok(_) => continue,
            Err(reason) => {
                unread.push(unread_receipt(&row, "id", &reason));
                damaged.push(id);
            }
        }
    }
    unmatched_states(store, states, holders, &mut damaged, unread)?;
    let ids: Vec<_> = ranked.iter().map(|(id, _, _)| id).chain(&damaged).map(String::as_str).collect();
    let live = live_held(store, "receipt", &ids, holders, unread)?;
    let old = receipts_to_remove(&ranked, &live);
    ranked.retain(|(id, _, _)| old.contains(id));
    ranked.sort_unstable_by_key(|(_, _, sequence)| std::cmp::Reverse(*sequence));
    candidates.extend(damaged.into_iter().filter(|id| !live.contains(id)).map(TypedValue::Text));
    candidates.extend(ranked.into_iter().map(|(id, _, _)| TypedValue::Text(id)));
    Ok(candidates)
}

fn scoped(
    store: &dyn RowStore, table: &str, scope: &[(&str, &str)], damaged: &mut Vec<TypedValue>, unread: &mut Vec<Unmet>,
) -> Result<BTreeMap<String, StorageRow>, DbError> {
    let which = standing(store, table, "id", all_eq(table, scope), unread)?;
    let mut rows = BTreeMap::new();
    let id_name = if table == "receipt_states" { "file states" } else { "id" };
    for row in store.query(table, Some(&which), &[], None, None).map_err(Db::kit)? {
        match row.text_in("id", id_name) {
            Ok(id) => { rows.insert(id.to_owned(), row); }
            Err(reason) => {
                unread.push(unread_receipt(&row, "id", &reason));
                if let Some(raw) = row.get("id").filter(|raw| !damaged.contains(raw)) {
                    damaged.push(raw.clone());
                }
            }
        }
    }
    Ok(rows)
}

fn unmatched_states(
    store: &dyn RowStore, states: BTreeMap<String, StorageRow>, holders: &LiveHolders,
    damaged: &mut Vec<String>, unread: &mut Vec<Unmet>,
) -> Result<(), DbError> {
    for (id, state) in states {
        if let Some(row) = by_id(store, "receipts", &id)? {
            if let Err(reason) = judge(store, &id, &row, Some(&state), unread)? {
                unread.push(unread_receipt(&row, "id", &reason));
                damaged.push(id);
            }
            continue;
        }
        let Err(reason) = state.int_in("sequence", "sequence") else { continue };
        unread.push(unread_receipt(&state, "id", &reason));
        if live_held(store, "receipt", &[&id], holders, unread)?.is_empty()
            && super::standing_links(store, "receipt_children", "child", &id, unread)?.is_empty()
        {
            store.delete("receipt_states", &eq("receipt_states", "id", &id)).map_err(Db::kit)?;
        }
    }
    Ok(())
}

fn by_id(store: &dyn RowStore, table: &str, id: &str) -> Result<Option<StorageRow>, DbError> {
    let which = eq(table, "id", id);
    Ok(store.query(table, Some(&which), &[], Some(1), None).map_err(Db::kit)?.pop())
}

fn judge(
    store: &dyn RowStore, id: &str, row: &StorageRow, state: Option<&StorageRow>, unread: &mut Vec<Unmet>,
) -> Result<Result<(String, i64), String>, DbError> {
    let which = eq("receipt_caller_env", "receipt", id);
    let mut env = store.query("receipt_caller_env", Some(&which), &[], None, None).map_err(Db::kit)?;
    normalize_caller_env(store, &mut env, true, unread)?;
    Ok(match (rank(row, state), Database::read_receipt_metadata(env)) {
        (Ok(ranked), Ok(_)) => Ok(ranked),
        (ranked, metadata) => Err([ranked.err(), metadata.err()].into_iter().flatten().collect::<Vec<_>>().join("; ")),
    })
}

fn rank(row: &StorageRow, state: Option<&StorageRow>) -> Result<(String, i64), String> {
    let state = state.ok_or_else(|| "it has no file states".to_owned())?;
    let receipt = receipt_of(row, state);
    let sequence = state.int_in("sequence", "sequence");
    let node = state.text_in("node", "node");
    let level = state.text_in("level", "level");
    let order = row.int_in("sequence", "sequence");
    match (receipt, sequence, node, level, order) {
        (Ok(receipt), Ok(sequence), Ok(_), Ok(_), Ok(_)) => Ok((receipt.code, sequence)),
        (receipt, sequence, node, level, order) => Err([
            receipt.err(), sequence.err(), node.err(), level.err(), order.err(),
        ].into_iter().flatten().collect::<Vec<_>>().join("; ")),
    }
}

#[cfg(test)]
#[path = "receipt_candidates_tests.rs"]
mod tests;
