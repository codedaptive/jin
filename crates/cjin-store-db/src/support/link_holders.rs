use super::{among::among, among_ints::among_ints, chunk::CHUNK, input_owners::InputOwners, input_row::input_row};
use super::{link_identity::link_identity, owner_words::owner_words, predicates::all_eq, ranked_owner::ranked_owner};
use super::registered_keys::registered_keys;
use crate::calls::{readable_call::TypedRow, unmet::{unread_input, Unmet}};
use ccsrv_db::{persistence_kit::{Column, RowStore, StoragePredicate, TypedValue}, Db, DbError};
use std::collections::{BTreeMap, BTreeSet, HashMap};

mod include;
mod include_listed;
mod include_missing;

const LINK_COLUMNS: [&str; 4] = ["scope", "owner", "key", "digest"];
type Holders = BTreeSet<(String, String, String)>;
type Damage = (Vec<Option<TypedValue>>, String);
type DamagedRows = HashMap<i64, Option<Damage>>;

#[derive(Clone, Eq, Ord, PartialEq, PartialOrd)]
enum Attribution {
    Ranked(bool, String, String),
    Keyless(String, String),
    Fallback,
}

#[derive(Default)]
struct IndexedDigests {
    digests: BTreeSet<String>,
    damaged: DamagedRows,
    unplaced: Vec<Damage>,
    damaged_by_digest: HashMap<String, Vec<i64>>,
}

pub(super) fn link_holders(
    store: &dyn RowStore, kind: &str, name: &str, hash: Option<&str>,
) -> Result<(Holders, Vec<Unmet>), DbError> {
    let mut unread = Vec::new();
    let mut named = BTreeMap::new();
    let mut out = Holders::new();
    let index = indexed_digests(store, kind, name, hash, &mut unread)?;
    let digests: Vec<&str> = index.digests.iter().map(String::as_str).collect();
    let reached = digests.chunks(CHUNK).map(|chunk| among("input_links", "digest", chunk));
    for which in reached.chain(non_text_digests("input_links")) {
        for link in store.query_projected("input_links", &LINK_COLUMNS, Some(&which), &[], None, None).map_err(Db::kit)? {
            let (scope, owner, key, digest, damage) = link_identity(&link)?;
            unread.extend(damage);
            if let Some(positions) = digest.as_ref().and_then(|id| index.damaged_by_digest.get(id)) {
                name_positions(&mut named, positions, ranked_owner(&link), owner.as_deref().zip(scope.as_deref()));
            }
            let (Some(scope), Some(owner)) = (scope, owner) else { continue };
            let keys = held_keys(store, &scope, &owner, key)?;
            out.extend(keys.into_iter().map(|key| (scope.clone(), owner.clone(), key)));
        }
    }
    name_damaged(named, &index, &mut unread);
    Ok((out, unread))
}

fn name_positions(
    named: &mut BTreeMap<i64, Attribution>, positions: &[i64], rank: Option<(bool, &str, &str)>, pair: Option<(&str, &str)>,
) {
    let candidate = match (rank, pair) {
        (Some((other, owner, scope)), _) => Attribution::Ranked(other, owner.into(), scope.into()),
        (None, Some((owner, scope))) if !owner.is_empty() && !scope.is_empty() => Attribution::Keyless(owner.into(), scope.into()),
        _ => Attribution::Fallback,
    };
    for &position in positions {
        let best = named.entry(position).or_insert(Attribution::Fallback);
        if candidate < *best { best.clone_from(&candidate); }
    }
}

fn name_damaged(named: BTreeMap<i64, Attribution>, index: &IndexedDigests, unread: &mut Vec<Unmet>) {
    let inferred = named.iter().filter(|(position, _)| index.damaged[*position].is_none())
        .map(|(_, best)| best).min().cloned().unwrap_or(Attribution::Fallback);
    let placed = named.into_iter().filter_map(|(position, best)| Some((index.damaged[&position].as_ref()?, best)));
    for ((identity, reason), best) in placed.chain(index.unplaced.iter().map(|damage| (damage, inferred.clone()))) {
        let words = match best {
            Attribution::Ranked(_, owner, scope) | Attribution::Keyless(owner, scope) => owner_words(&scope, &owner),
            Attribution::Fallback => InputOwners::FALLBACK.into(),
        };
        unread.push(unread_input("input_rows", identity.clone(), &words, reason));
    }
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
    let (positions, damaged, unplaced) = matching_positions(store, kind, name, hash)?;
    let mut index = IndexedDigests { damaged, unplaced, ..IndexedDigests::default() };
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
    -> Result<(Vec<i64>, DamagedRows, Vec<Damage>), DbError> {
    let columns = ["position", "kind", "name", "hash"];
    let which = all_eq("input_rows", &[("kind", kind), ("name", name)]);
    let (mut positions, mut damaged, mut unplaced) = (Vec::new(), DamagedRows::new(), Vec::<Damage>::new());
    for row in store.query_projected("input_rows", &columns, Some(&which), &[], None, None).map_err(Db::kit)? {
        if hash.is_some_and(|wanted| row.text_in("hash", "hash").is_ok_and(|stored| stored != wanted)) {
            continue;
        }
        let damage = input_row(&row).err().map(|reason| (columns.map(|c| row.get(c).cloned()).into(), reason));
        let Some(position) = row.int_in("position", "position").ok().filter(|&p| usize::try_from(p).is_ok()) else {
            unplaced.extend(damage);
            continue;
        };
        positions.push(position);
        if damage.is_some() { damaged.insert(position, damage); }
    }
    if !unplaced.is_empty() {
        let placed = positions.len();
        include_missing::include_missing(store, &mut positions)?;
        damaged.extend(positions[placed..].iter().map(|&position| (position, None)));
    }
    Ok((positions, damaged, unplaced))
}

#[cfg(test)]
#[path = "link_holders_tests.rs"]
mod tests;
