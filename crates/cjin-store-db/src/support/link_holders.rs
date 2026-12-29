use super::among::among;
use super::among_ints::among_ints;
use super::chunk::CHUNK;
use super::input_owners::InputOwners;
use super::input_row::input_row;
use super::link_identity::link_identity;
use super::owner_words::owner_words;
use super::predicates::all_eq;
use super::registered_keys::registered_keys;
use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::{unread_input, Unmet};
use ccsrv_db::persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};
use ccsrv_db::{Db, DbError};
use std::collections::{BTreeSet, HashMap};

mod include;
mod include_listed;

const LINK_COLUMNS: [&str; 4] = ["scope", "owner", "key", "digest"];
type Holders = BTreeSet<(String, String, String)>;
type DamagedRows = HashMap<i64, (Vec<Option<TypedValue>>, String)>;

#[derive(Default)]
struct IndexedDigests {
    digests: BTreeSet<String>,
    damaged: DamagedRows,
    damaged_by_digest: HashMap<String, Vec<i64>>,
}

pub(super) fn link_holders(
    store: &dyn RowStore, kind: &str, name: &str, hash: Option<&str>,
) -> Result<(Holders, Vec<Unmet>), DbError> {
    let mut unread = Vec::new();
    let mut named = BTreeSet::new();
    let mut out = Holders::new();
    let index = indexed_digests(store, kind, name, hash, &mut unread)?;
    let digests: Vec<&str> = index.digests.iter().map(String::as_str).collect();
    let reached = digests.chunks(CHUNK).map(|chunk| among("input_links", "digest", chunk));
    for which in reached.chain(non_text_digests("input_links")) {
        for link in store.query_projected("input_links", &LINK_COLUMNS, Some(&which), &[], None, None).map_err(Db::kit)? {
            let (scope, owner, key, digest, damage) = link_identity(&link)?;
            unread.extend(damage);
            let (Some(scope), Some(owner)) = (scope, owner) else { continue };
            if let Some(positions) = digest.as_ref().and_then(|id| index.damaged_by_digest.get(id)) {
                named.extend(positions.iter().map(|&position| (position, scope.clone(), owner.clone())));
            }
            let key = key.filter(|_| link.text_in("scope", "scope").is_ok());
            let keys = held_keys(store, &scope, &owner, key)?;
            out.extend(keys.into_iter().map(|key| (scope.clone(), owner.clone(), key)));
        }
    }
    for (position, scope, owner) in named {
        let (identity, reason) = &index.damaged[&position];
        unread.push(unread_input("input_rows", identity.clone(), &owner_words(&scope, &owner), reason));
    }
    Ok((out, unread))
}

fn held_keys(store: &dyn RowStore, scope: &str, owner: &str, key: Option<String>) -> Result<BTreeSet<String>, DbError> {
    match key {
        Some(key) => Ok([key].into()),
        None if scope == "test" => registered_keys(store, owner),
        None => Ok(BTreeSet::new()),
    }
}

fn non_text_digests(table: &str) -> [StoragePredicate; 3] {
    let digest = Column::new(table, "digest");
    [
        StoragePredicate::IsNull(digest.clone()),
        StoragePredicate::Lt(digest.clone(), TypedValue::Text(String::new())),
        StoragePredicate::Gte(digest, TypedValue::Blob(Vec::new())),
    ]
}

fn indexed_digests(store: &dyn RowStore, kind: &str, name: &str, hash: Option<&str>, unread: &mut Vec<Unmet>)
    -> Result<IndexedDigests, DbError> {
    let (positions, damaged) = matching_positions(store, kind, name, hash)?;
    let mut index = IndexedDigests { damaged, ..IndexedDigests::default() };
    let columns = ["digest", "position"];
    for chunk in positions.chunks(CHUNK) {
        let which = among_ints("input_members", "position", chunk);
        for member in store.query_projected("input_members", &columns, Some(&which), &[], None, None).map_err(Db::kit)? {
            let Ok(position) = member.int_in("position", "position") else { continue };
            match member.text_in("digest", "digest") {
                Ok(digest) => index.include(digest, position),
                Err(reason) => {
                    let identity = columns.map(|column| member.get(column).cloned());
                    unread.push(unread_input("input_members", identity.into(), InputOwners::FALLBACK, &reason));
                }
            }
        }
    }
    index.include_listed(store, unread)?;
    Ok(index)
}

fn matching_positions(store: &dyn RowStore, kind: &str, name: &str, hash: Option<&str>)
    -> Result<(Vec<i64>, DamagedRows), DbError> {
    let columns = ["position", "kind", "name", "hash"];
    let which = all_eq("input_rows", &[("kind", kind), ("name", name)]);
    let mut positions = Vec::new();
    let mut damaged = DamagedRows::new();
    for row in store.query_projected("input_rows", &columns, Some(&which), &[], None, None).map_err(Db::kit)? {
        if hash.is_some_and(|wanted| row.text_in("hash", "hash").is_ok_and(|stored| stored != wanted)) {
            continue;
        }
        let Ok(position) = row.int_in("position", "position") else { continue };
        if usize::try_from(position).is_err() { continue; }
        positions.push(position);
        if let Err(reason) = input_row(&row) {
            damaged.insert(position, (columns.map(|c| row.get(c).cloned()).into(), reason));
        }
    }
    Ok((positions, damaged))
}

#[cfg(test)]
#[path = "link_holders_tests.rs"]
mod tests;
