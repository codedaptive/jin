use crate::calls::readable_call::TypedRow;
use crate::calls::row_match::row_match;
use crate::calls::unmet::{unread_input, Unmet};
use crate::support::among_ints::among_ints;
use crate::support::chunk::CHUNK;
use crate::support::input_owners::InputOwners;
use crate::support::owner_words::owner_words;
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore, StoragePredicate::{self, And, Gt, IsNull, Lte, Or}, TypedValue::{self, Int}};
use ccsrv_db::{Db, DbError};
use cjin_rows::GROUP;
use std::collections::{HashMap, HashSet};

mod held_member;
use held_member::held_member;

const SETS: &str = InputOwners::FALLBACK;

pub(super) fn sweep_rows(
    store: &dyn RowStore, after: &[String], unread: &mut Vec<Unmet>,
) -> Result<Option<Vec<String>>, DbError> {
    let position = Column::new("input_rows", "position");
    let last: Option<i64> = after.first().and_then(|s| s.parse().ok());
    let which = last.map(|last| Gt(position.clone(), Int(last)));
    let order = [OrderClause::ascending(position)];
    let rows = store.query("input_rows", which.as_ref(), &order, Some(CHUNK), None).map_err(Db::kit)?;
    let mut ids = Vec::with_capacity(rows.len());
    for row in &rows {
        match row.int_in("position", "position") {
            Ok(id) => ids.push(id),
            Err(reason) => {
                store.delete("input_rows", &row_match("input_rows", row)).map_err(Db::kit)?;
                let identity = ["position", "kind", "name", "hash"].map(|column| row.get(column).cloned());
                unread.push(unread_input("input_rows", identity.into(), SETS, &reason));
            }
        }
    }
    let full = rows.len() == CHUNK;
    let upto = ids.last().copied().or(last).filter(|_| full);
    let next = full.then(|| upto.iter().map(ToString::to_string).collect());
    let held = held(store, last, upto, unread)?;
    ids.retain(|id| !held.contains(id));
    if !ids.is_empty() {
        store.delete("input_rows", &among_ints("input_rows", "position", &ids)).map_err(Db::kit)?;
    }
    Ok(next)
}

fn held(
    store: &dyn RowStore, after: Option<i64>, upto: Option<i64>, unread: &mut Vec<Unmet>,
) -> Result<HashSet<i64>, DbError> {
    let position = Column::new("input_members", "position");
    let range = after.map(|id| Gt(position.clone(), Int(id))).into_iter()
        .chain(upto.map(|id| Lte(position.clone(), Int(id))))
        .collect();
    let which = if after.is_none() { Or(vec![And(range), IsNull(position)]) } else { And(range) };
    let members = store.query_projected("input_members", &["digest", "position"], Some(&which), &[], None, None)
        .map_err(Db::kit)?;
    let mut positions = HashSet::new();
    let mut damaged = Vec::new();
    for member in &members {
        match (member.text_in("digest", "digest"), member.int_in("position", "position")) {
            (Ok(_), Ok(id)) => {
                positions.insert(id);
            }
            (Err(reason), Ok(id)) => damaged.push((id, member.get("digest").cloned(), reason)),
            (digest, Err(reason)) => {
                let name = InputOwners::for_digest(store, member.get("digest"))?;
                if !held_member(store, digest.as_ref().ok().copied())? {
                    store.delete("input_members", &row_match("input_members", member)).map_err(Db::kit)?;
                }
                let reasons: Vec<_> = digest.err().into_iter().chain([reason]).collect();
                let identity = ["digest", "position"].map(|column| member.get(column).cloned());
                name_member(unread, identity.into(), &name, &reasons.join("; "));
            }
        }
    }
    if !damaged.is_empty() {
        sweep_damaged(store, damaged, &mut positions, unread)?;
    }
    Ok(positions)
}

fn name_member(unread: &mut Vec<Unmet>, identity: Vec<Option<TypedValue>>, owner: &str, reason: &str) {
    let finding = unread_input("input_members", identity, owner, reason);
    if let Some(prior) = unread.iter_mut().find(|item| item.key == finding.key) {
        prior.unread.name = finding.unread.name;
    } else {
        unread.push(finding);
    }
}

fn sweep_damaged(
    store: &dyn RowStore, damaged: Vec<(i64, Option<TypedValue>, String)>, held: &mut HashSet<i64>, unread: &mut Vec<Unmet>,
) -> Result<(), DbError> {
    let positions: HashSet<_> = damaged.iter().map(|(id, _, _)| *id).collect();
    let linked = InputOwners::linked_positions(store, Some(&positions))?;
    let which = among_ints("input_rows", "position", &positions.into_iter().collect::<Vec<_>>());
    let rows = store.query_projected("input_rows", &["position", "kind", "name"], Some(&which), &[], None, None).map_err(Db::kit)?;
    let groups: HashMap<_, _> = rows.iter().filter_map(|row| {
        if row.text_in("kind", "kind").ok()? != GROUP { return None; }
        Some((row.int_in("position", "position").ok()?, owner_words("group", row.text_in("name", "name").ok()?)))
    }).collect();
    for (id, raw, reason) in damaged {
        let owner = linked.get(&id).or_else(|| groups.get(&id)).map_or(InputOwners::FALLBACK, String::as_str);
        let identity = vec![raw.clone(), Some(TypedValue::Int(id))];
        name_member(unread, identity, owner, &reason);
        let Some(value) = raw.filter(|_| !linked.contains_key(&id)) else {
            held.insert(id);
            continue;
        };
        let column = Column::new("input_members", "digest");
        let digest = match value {
            TypedValue::Null => StoragePredicate::IsNull(column),
            _ => StoragePredicate::Eq(column, value),
        };
        let at = among_ints("input_members", "position", &[id]);
        store.delete("input_members", &StoragePredicate::And(vec![digest, at])).map_err(Db::kit)?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "sweep_rows_tests.rs"]
mod tests;
