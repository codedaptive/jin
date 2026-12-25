use crate::inputs::{among, among_ints, CHUNK};
use crate::predicates::{all_eq, eq};
use ccsrv_db::persistence_kit::{RowStore, StoragePredicate};
use ccsrv_db::{int_of, text_of, Db, DbError};
use cjin_rows::{Row, GROUP};
use cjin_store::{group_kept, NamedBy};

type Group = (String, String);

pub(crate) fn live(store: &dyn RowStore, group: &Row) -> Result<bool, DbError> {
    group_kept((group.name.clone(), group.hash.clone()), |key| named_by(store, key))
}

pub(crate) fn exists(store: &dyn RowStore, table: &str, pairs: &[(&str, &str)]) -> Result<bool, DbError> {
    Ok(!store.query(table, Some(&all_eq(table, pairs)), &[], Some(1), None).map_err(Db::kit)?.is_empty())
}

fn named_by(store: &dyn RowStore, group: &Group) -> Result<NamedBy<Group>, DbError> {
    let row: [(&str, &str); 3] = [("kind", GROUP), ("name", &group.0), ("hash", &group.1)];
    if exists(store, "paths", &row)? || in_read_record(store, &row)? {
        return Ok(NamedBy::Root);
    }
    let mut parents = legacy_parents(store, group)?;
    for input in store.query("input_rows", Some(&all_eq("input_rows", &row)), &[], None, None).map_err(Db::kit)? {
        match holding_sets(store, int_of(&input, "position"))? {
            NamedBy::Root => return Ok(NamedBy::Root),
            NamedBy::Groups(owners) => parents.extend(owners),
        }
    }
    Ok(NamedBy::Groups(parents))
}

fn in_read_record(store: &dyn RowStore, group: &[(&str, &str)]) -> Result<bool, DbError> {
    for (table, column, scope) in [("registration_rows", "test", "test"), ("inventory_rows", "source", "inventory")] {
        for row in store.query(table, Some(&all_eq(table, group)), &[], None, None).map_err(Db::kit)? {
            let (owner, key) = (text_of(&row, column), text_of(&row, "key"));
            let listed = scope == "test" || exists(store, "inventory", &[("source", &owner), ("key", &key)])?;
            if listed && !exists(store, "input_links", &[("scope", scope), ("owner", &owner), ("key", &key)])? {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

fn holding_sets(store: &dyn RowStore, position: i64) -> Result<NamedBy<Group>, DbError> {
    let at = among_ints("input_members", "position", &[position]);
    let mut owners = Vec::new();
    let mut offset = 0;
    loop {
        let chunk = store.query("input_members", Some(&at), &[], Some(CHUNK), Some(offset)).map_err(Db::kit)?;
        if chunk.is_empty() {
            return Ok(NamedBy::Groups(owners));
        }
        let digests: Vec<_> = chunk.iter().map(|member| text_of(member, "digest")).collect();
        let held = among("input_links", "digest", &digests.iter().map(String::as_str).collect::<Vec<_>>());
        let results = StoragePredicate::And(vec![held.clone(), among("input_links", "scope", &["test", "inventory"])]);
        if !store.query("input_links", Some(&results), &[], Some(1), None).map_err(Db::kit)?.is_empty() {
            return Ok(NamedBy::Root);
        }
        let groups = StoragePredicate::And(vec![held, eq("input_links", "scope", "group")]);
        let links = store.query("input_links", Some(&groups), &[], None, None).map_err(Db::kit)?;
        owners.extend(links.iter().map(|link| (text_of(link, "owner"), text_of(link, "key"))));
        if chunk.len() < CHUNK {
            return Ok(NamedBy::Groups(owners));
        }
        offset += CHUNK;
    }
}

fn legacy_parents(store: &dyn RowStore, group: &Group) -> Result<Vec<Group>, DbError> {
    let which = all_eq("groups", &[("kind", GROUP), ("member", &group.0), ("member_hash", &group.1)]);
    let mut parents = Vec::new();
    for row in store.query("groups", Some(&which), &[], None, None).map_err(Db::kit)? {
        let (name, hash) = (text_of(&row, "name"), text_of(&row, "hash"));
        if !exists(store, "input_links", &[("scope", "group"), ("owner", &name), ("key", &hash)])? {
            parents.push((name, hash));
        }
    }
    Ok(parents)
}
