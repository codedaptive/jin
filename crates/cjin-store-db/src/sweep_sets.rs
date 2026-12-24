use super::inputs::{among, among_ints, CHUNK};
use super::set_cache::SetCache;
use super::predicates::{all_eq, eq};
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{int_of, text_of, Db, DbError};
use cjin_rows::{Row, GROUP};
use std::collections::BTreeSet;

pub(super) fn sweep_sets(store: &dyn RowStore, mut digests: BTreeSet<String>) -> Result<(), DbError> {
    let mut cache = SetCache::default();
    while let Some(digest) = digests.pop_first() {
        if linked(store, &[&digest])? {
            continue;
        }
        let which = eq("input_sets", "digest", &digest);
        let rows = cache.rows(store, &digest)?.unwrap_or_default();
        store.delete("input_sets", &which).map_err(Db::kit)?;
        store.delete("input_members", &eq("input_members", "digest", &digest)).map_err(Db::kit)?;
        for row in rows.iter().filter(|r| r.kind == GROUP) {
            if live(store, row)? {
                continue;
            }
            let link = all_eq("input_links", &[("scope", "group"), ("owner", &row.name), ("key", &row.hash)]);
            for group in store.query("input_links", Some(&link), &[], Some(1), None).map_err(Db::kit)? {
                digests.insert(text_of(&group, "digest"));
                store.delete("input_links", &link).map_err(Db::kit)?;
            }
        }
    }
    Ok(())
}

pub(super) fn live(store: &dyn RowStore, group: &Row) -> Result<bool, DbError> {
    let which = all_eq("input_rows", &[("kind", GROUP), ("name", &group.name), ("hash", &group.hash)]);
    for row in store.query("input_rows", Some(&which), &[], None, None).map_err(Db::kit)? {
        let at = among_ints("input_members", "position", &[int_of(&row, "position")]);
        let mut offset = 0;
        loop {
            let chunk = store.query("input_members", Some(&at), &[], Some(CHUNK), Some(offset)).map_err(Db::kit)?;
            if chunk.is_empty() {
                break;
            }
            let digests: Vec<_> = chunk.iter().map(|member| text_of(member, "digest")).collect();
            if linked(store, &digests.iter().map(String::as_str).collect::<Vec<_>>())? {
                return Ok(true);
            }
            if chunk.len() < CHUNK {
                break;
            }
            offset += CHUNK;
        }
    }
    named(store, group)
}

fn named(store: &dyn RowStore, group: &Row) -> Result<bool, DbError> {
    for table in ["paths", "registration_rows", "inventory_rows"] {
        let which = all_eq(table, &[("kind", GROUP), ("name", &group.name), ("hash", &group.hash)]);
        if !store.query(table, Some(&which), &[], Some(1), None).map_err(Db::kit)?.is_empty() {
            return Ok(true);
        }
    }
    Ok(false)
}

fn linked(store: &dyn RowStore, digests: &[&str]) -> Result<bool, DbError> {
    let which = among("input_links", "digest", digests);
    Ok(!store.query("input_links", Some(&which), &[], Some(1), None).map_err(Db::kit)?.is_empty())
}
