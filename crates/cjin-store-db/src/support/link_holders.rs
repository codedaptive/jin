use super::among::among;
use super::among_ints::among_ints;
use super::chunk::CHUNK;
use super::input_row::input_row;
use super::owner_words::owner_words;
use super::predicates::all_eq;
use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::{unread_input, Unmet};
use ccsrv_db::persistence_kit::{RowStore, TypedValue};
use ccsrv_db::{int_of, text_of, Db, DbError};
use std::collections::{BTreeSet, HashMap};

const UNREADABLE: i64 = -1;
type Holders = BTreeSet<(String, String, String)>;
type DamagedRows = HashMap<i64, (Vec<Option<TypedValue>>, String)>;

struct IndexedDigests {
    digests: BTreeSet<String>,
    damaged: DamagedRows,
    damaged_by_digest: HashMap<String, Vec<i64>>,
}

pub(super) fn link_holders(
    store: &dyn RowStore, kind: &str, name: &str, hash: Option<&str>,
) -> Result<(Holders, Vec<Unmet>), DbError> {
    let mut out = BTreeSet::new();
    let mut unread = Vec::new();
    let mut named = BTreeSet::new();
    let index = indexed_digests(store, kind, name, hash, &mut unread)?;
    let digests: Vec<&str> = index.digests.iter().map(String::as_str).collect();
    let columns = ["scope", "owner", "key", "digest"];
    for chunk in digests.chunks(CHUNK) {
        let which = among("input_links", "digest", chunk);
        for link in store.query_projected("input_links", &columns, Some(&which), &[], None, None).map_err(Db::kit)? {
            out.insert((text_of(&link, "scope"), text_of(&link, "owner"), text_of(&link, "key")));
            let positions = link.text_in("digest", "digest").ok().and_then(|d| index.damaged_by_digest.get(d));
            if let (Some(positions), Some(TypedValue::Text(scope)), Some(TypedValue::Text(owner))) =
                (positions, link.get("scope"), link.get("owner"))
            {
                named.extend(positions.iter().map(|&position| (position, scope.clone(), owner.clone())));
            }
        }
    }
    for (position, scope, owner) in named {
        let (identity, reason) = &index.damaged[&position];
        unread.push(unread_input("input_rows", identity.clone(), &owner_words(&scope, &owner), reason));
    }
    Ok((out, unread))
}

fn indexed_digests(store: &dyn RowStore, kind: &str, name: &str, hash: Option<&str>, unread: &mut Vec<Unmet>)
    -> Result<IndexedDigests, DbError> {
    let (mut positions, damaged) = matching_positions(store, kind, name, hash)?;
    positions.push(UNREADABLE);
    let mut digests = BTreeSet::new();
    let mut damaged_by_digest: HashMap<String, Vec<i64>> = HashMap::new();
    for chunk in positions.chunks(CHUNK) {
        let which = among_ints("input_members", "position", chunk);
        for member in store.query_projected("input_members", &["digest", "position"], Some(&which), &[], None, None).map_err(Db::kit)? {
            let digest = text_of(&member, "digest");
            if let Some(position) = member.int_in("position", "position").ok().filter(|p| damaged.contains_key(p)) {
                damaged_by_digest.entry(digest.clone()).or_default().push(position);
            }
            digests.insert(digest);
        }
    }
    digests.extend(super::unreadable_sets::unreadable_sets(store, unread)?);
    Ok(IndexedDigests { digests, damaged, damaged_by_digest })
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
        match input_row(&row) {
            Ok((_, position)) => {
                if let Ok(id) = i64::try_from(position) { positions.push(id); }
            }
            Err(reason) => match row.int_in("position", "position") {
                Ok(position) if usize::try_from(position).is_ok() => {
                    positions.push(position);
                    damaged.insert(position, (columns.map(|c| row.get(c).cloned()).into(), reason));
                }
                _ => positions.push(int_of(&row, "position")),
            },
        }
    }
    Ok((positions, damaged))
}

#[cfg(test)]
#[path = "link_holders_tests.rs"]
mod tests;
