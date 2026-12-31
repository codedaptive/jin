use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::{unread_input, Unmet};
use crate::pruning::exists::exists;
use crate::support::among::among;
use crate::support::among_ints::among_ints;
use crate::support::chunk::CHUNK;
use crate::support::input_row::input_row;
use crate::support::owner_words::owner_words;
use crate::support::predicates::{all_eq, eq};
use ccsrv_db::persistence_kit::{RowStore, StoragePredicate, StorageRow};
use ccsrv_db::{Db, DbError};
use cjin_rows::{Row, GROUP};
use cjin_store::{group_kept, NamedBy};

type Group = (String, String);

pub(crate) fn live(store: &dyn RowStore, group: &Row, unread: &mut Vec<Unmet>) -> Result<bool, DbError> {
    group_kept((group.name.clone(), group.hash.clone()), |group| named_by(store, group, unread))
}

fn named_by(store: &dyn RowStore, group: &Group, unread: &mut Vec<Unmet>) -> Result<NamedBy<Group>, DbError> {
    let row = cells(group);
    if exists(store, "paths", &row)? || in_read_record(store, group, unread)? {
        return Ok(NamedBy::Root);
    }
    let mut parents = legacy_parents(store, group, unread)?;
    for input in store.query("input_rows", Some(&all_eq("input_rows", &row)), &[], None, None).map_err(Db::kit)? {
        let position = input_row(&input).and_then(|(_, p)| {
            i64::try_from(p).map_err(|_| "its position cannot be read".to_owned())
        });
        let identity = ["position", "kind", "name", "hash"];
        let Some(position) = readable(group, unread, "input_rows", &input, &identity, position) else {
            continue;
        };
        match holding_sets(store, group, position, unread)? {
            NamedBy::Root => return Ok(NamedBy::Root),
            NamedBy::Groups(owners) => parents.extend(owners),
        }
    }
    Ok(NamedBy::Groups(parents))
}

fn in_read_record(store: &dyn RowStore, group: &Group, unread: &mut Vec<Unmet>) -> Result<bool, DbError> {
    for (table, column, scope) in [("registration_rows", "test", "test"), ("inventory_rows", "source", "inventory")] {
        for row in store.query(table, Some(&all_eq(table, &cells(group))), &[], None, None).map_err(Db::kit)? {
            let identity = [column, "key", "kind", "name"];
            let named = pair(&row, column, "key");
            let Some((owner, key)) = readable(group, unread, table, &row, &identity, named) else {
                continue;
            };
            let listed = scope == "test" || exists(store, "inventory", &[("source", owner), ("key", key)])?;
            if listed && !exists(store, "input_links", &[("scope", scope), ("owner", owner), ("key", key)])? {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

fn holding_sets(
    store: &dyn RowStore, group: &Group, position: i64, unread: &mut Vec<Unmet>,
) -> Result<NamedBy<Group>, DbError> {
    let at = among_ints("input_members", "position", &[position]);
    let mut owners = Vec::new();
    let mut offset = 0;
    loop {
        let chunk = store.query("input_members", Some(&at), &[], Some(CHUNK), Some(offset)).map_err(Db::kit)?;
        if chunk.is_empty() {
            return Ok(NamedBy::Groups(owners));
        }
        let mut digests = Vec::with_capacity(chunk.len());
        for member in &chunk {
            let digest = member.text_in("digest", "digest");
            let Some(digest) = readable(group, unread, "input_members", member, &["digest", "position"], digest) else {
                return Ok(NamedBy::Root);
            };
            digests.push(digest);
        }
        let held = among("input_links", "digest", &digests);
        let results = StoragePredicate::And(vec![held.clone(), among("input_links", "scope", &["test", "inventory"])]);
        if !store.query("input_links", Some(&results), &[], Some(1), None).map_err(Db::kit)?.is_empty() {
            return Ok(NamedBy::Root);
        }
        let groups = StoragePredicate::And(vec![held, eq("input_links", "scope", "group")]);
        for link in store.query("input_links", Some(&groups), &[], None, None).map_err(Db::kit)? {
            let named = pair(&link, "owner", "key");
            let Some((owner, key)) = readable(group, unread, "input_links", &link, &["scope", "owner", "key"], named) else {
                continue;
            };
            owners.push((owner.to_owned(), key.to_owned()));
        }
        if chunk.len() < CHUNK {
            return Ok(NamedBy::Groups(owners));
        }
        offset += CHUNK;
    }
}

fn legacy_parents(store: &dyn RowStore, group: &Group, unread: &mut Vec<Unmet>) -> Result<Vec<Group>, DbError> {
    let which = all_eq("groups", &[("kind", GROUP), ("member", &group.0), ("member_hash", &group.1)]);
    let mut parents = Vec::new();
    for row in store.query("groups", Some(&which), &[], None, None).map_err(Db::kit)? {
        let identity = ["name", "hash", "kind", "member"];
        let Some((name, hash)) = readable(group, unread, "groups", &row, &identity, pair(&row, "name", "hash")) else {
            continue;
        };
        if !exists(store, "input_links", &[("scope", "group"), ("owner", name), ("key", hash)])? {
            parents.push((name.to_owned(), hash.to_owned()));
        }
    }
    Ok(parents)
}

fn cells(group: &Group) -> [(&str, &str); 3] {
    [("kind", GROUP), ("name", &group.0), ("hash", &group.1)]
}

fn readable<T>(
    group: &Group, unread: &mut Vec<Unmet>, table: &str, row: &StorageRow, columns: &[&str], value: Result<T, String>,
) -> Option<T> {
    value.map_err(|reason| {
        let identity = columns.iter().map(|&column| row.get(column).cloned()).collect();
        unread.push(unread_input(table, identity, &owner_words("group", &group.0), &reason));
    }).ok()
}

fn pair<'a>(row: &'a StorageRow, first: &str, second: &str) -> Result<(&'a str, &'a str), String> {
    match (row.text_in(first, first), row.text_in(second, second)) {
        (Ok(a), Ok(b)) => Ok((a, b)),
        (a, b) => Err([a.err(), b.err()].into_iter().flatten().collect::<Vec<_>>().join("; ")),
    }
}

#[cfg(test)]
#[path = "live_tests.rs"]
pub(crate) mod tests;
