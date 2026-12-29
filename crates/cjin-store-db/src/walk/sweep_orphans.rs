use crate::calls::{readable_call::TypedRow, row_match::row_match, unmet::{unread_input, unread_stored, Unmet, PRUNE_REMOVED}};
use crate::support::{among::among, chunk::CHUNK, owner_words::owner_words, predicates::all_eq};
use crate::pruning::{live::live, sweep_sets::sweep_sets};
use super::name_unread_members::name_unread_members;
use sweep_damaged_links::sweep_damaged_links;
use ccsrv_db::{Db, DbError, persistence_kit::{Column, OrderClause, RowStore, StoragePredicate::{self, Gt, Gte, IsNull, Lt, Or}, StorageRow, TypedValue::{Blob, Text}}};
use cjin_rows::{old_startup_runner, Row, GROUP};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

mod sweep_damaged_links;
const SETS: &str = "the store's input sets";

pub(super) fn sweep_orphans(
    store: &dyn RowStore, after: &[String], unread: &mut Vec<Unmet>,
) -> Result<Option<Vec<String>>, DbError> {
    let link_cursor = |kept: usize| vec!["links".to_owned(), kept.to_string()];
    let last_digest = match after {
        [] => { sweep_receipt_env(store, unread)?; None }
        [last] => Some(last),
        [_, kept] => return Ok(sweep_damaged_links(store, kept.parse().unwrap_or(0), unread)?.map(link_cursor)),
        _ => None,
    };
    let digest = Column::new("input_sets", "digest");
    let which = last_digest.map(|last| Gt(digest.clone(), Text(last.clone())));
    let order = [OrderClause::ascending(digest)];
    let sets = store.query_projected("input_sets", &["digest", "members"], which.as_ref(), &order, Some(CHUNK), None)
        .map_err(Db::kit)?;
    let digests = readable_digests(store, &sets, unread)?;
    let next = match (sets.len(), digests.last().or(last_digest)) {
        (CHUNK, Some(last)) => vec![last.clone()],
        (CHUNK, None) => vec!["sets".into(), "prefix".into(), "deleted".into()],
        _ => link_cursor(0),
    };
    let mut links = links_by_digest(store, &digests, unread)?;
    let mut orphans = BTreeMap::new();
    for digest in digests {
        if let Some(name) = unlink_dead(store, &links.remove(&digest).unwrap_or_default(), unread)? {
            orphans.insert(digest, name);
        }
    }
    name_unread_members(store, &sets, &orphans, unread)?;
    if !orphans.is_empty() {
        sweep_sets(store, orphans, unread)?;
    }
    Ok(Some(next))
}

fn readable_digests(store: &dyn RowStore, sets: &[StorageRow], unread: &mut Vec<Unmet>) -> Result<Vec<String>, DbError> {
    let mut digests = Vec::with_capacity(sets.len());
    for set in sets {
        match set.text_in("digest", "digest") {
            Ok(digest) => digests.push(digest.to_owned()),
            Err(reason) => {
                store.delete("input_sets", &row_match("input_sets", set)).map_err(Db::kit)?;
                unread.push(unread_input("input_sets", vec![set.get("digest").cloned()], SETS, &reason));
            }
        }
    }
    Ok(digests)
}

fn links_by_digest(
    store: &dyn RowStore, digests: &[String], unread: &mut Vec<Unmet>,
) -> Result<HashMap<String, Vec<StorageRow>>, DbError> {
    const TABLE: &str = "input_links";
    let wanted: Vec<_> = digests.iter().map(String::as_str).collect();
    let which = Or(vec![among(TABLE, "digest", &wanted), unreadable(Column::new(TABLE, "digest"))]);
    let rows = store.query_projected(TABLE, &["digest", "scope", "owner", "key"], Some(&which), &[], None, None)
        .map_err(Db::kit)?;
    let mut links: HashMap<_, Vec<_>> = HashMap::new();
    for link in rows {
        match link.text_in("digest", "digest").map(str::to_owned) {
            Ok(digest) => links.entry(digest).or_default().push(link),
            Err(reason) => remove_link(store, &link, &reason, unread)?,
        }
    }
    Ok(links)
}

fn unreadable(column: Column) -> StoragePredicate {
    Or(vec![IsNull(column.clone()), Lt(column.clone(), Text(String::new())), Gte(column, Blob(Vec::new()))])
}

fn remove_link(store: &dyn RowStore, link: &StorageRow, reason: &str, unread: &mut Vec<Unmet>) -> Result<(), DbError> {
    store.delete("input_links", &row_match("input_links", link)).map_err(Db::kit)?;
    unread.push(unread_link(link, reason));
    Ok(())
}

fn unlink_dead(store: &dyn RowStore, links: &[StorageRow], unread: &mut Vec<Unmet>) -> Result<Option<String>, DbError> {
    let mut kept = false;
    let mut name = None;
    for link in links {
        match (link.text_in("scope", "scope"), link.text_in("owner", "owner"), link.text_in("key", "key")) {
            (Ok(scope), Ok(owner), Ok(key)) => {
                if scope != "group" || live(store, &Row::new(GROUP, owner, key), unread)? {
                    kept = true;
                    continue;
                }
                name.get_or_insert_with(|| owner_words(scope, owner));
                if old_startup_runner(owner).is_some() {
                    unread.push(unread_link(link, "it is stored in a form this Jin cannot read"));
                }
                let dead = all_eq("input_links", &[("scope", scope), ("owner", owner), ("key", key)]);
                store.delete("input_links", &dead).map_err(Db::kit)?;
            }
            (scope, owner, key) => {
                let reasons: Vec<_> = [scope.err(), owner.err(), key.err()].into_iter().flatten().collect();
                remove_link(store, link, &reasons.join("; "), unread)?;
            }
        }
    }
    Ok((!kept).then(|| name.unwrap_or_else(|| "?".into())))
}

fn unread_link(link: &StorageRow, reason: &str) -> Unmet {
    let identity = ["scope", "owner", "key"].map(|column| link.get(column).cloned());
    let name = match (link.text_in("scope", "scope"), link.text_in("owner", "owner")) {
        (Ok(scope), Ok(owner)) => owner_words(scope, owner),
        _ => SETS.to_owned(),
    };
    unread_input("input_links", identity.into(), &name, reason)
}

fn sweep_receipt_env(store: &dyn RowStore, unread: &mut Vec<Unmet>) -> Result<(), DbError> {
    const TABLE: &str = "receipt_caller_env";
    const KEY: [&str; 2] = ["receipt", "name"];
    let mut owners = BTreeSet::new();
    for row in store.query_projected(TABLE, &KEY, None, &[], None, None).map_err(Db::kit)? {
        let reason = match row.text_in("receipt", "receipt") {
            Ok(owner) => { owners.insert(owner.to_owned()); continue }
            Err(reason) => reason,
        };
        store.delete(TABLE, &row_match(TABLE, &row)).map_err(Db::kit)?;
        let identity = KEY.map(|name| row.get(name).cloned()).into();
        unread.push(unread_stored(TABLE, identity, "the store's environment values", PRUNE_REMOVED, &reason));
    }
    for chunk in owners.iter().map(String::as_str).collect::<Vec<_>>().chunks(CHUNK) {
        let held = store.query_projected("receipts", &["id"], Some(&among("receipts", "id", chunk)), &[], None, None).map_err(Db::kit)?;
        let held: HashSet<_> = held.iter().filter_map(|row| row.text_in("id", "id").ok()).collect();
        for owner in chunk.iter().filter(|owner| !held.contains(*owner)) {
            store.delete(TABLE, &all_eq(TABLE, &[("receipt", *owner)])).map_err(Db::kit)?;
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "sweep_orphans_tests.rs"]
mod tests;
