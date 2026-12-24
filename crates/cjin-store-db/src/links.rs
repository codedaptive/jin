use super::inputs::{among, among_ints, CHUNK};
use super::predicates::*;
use super::Database;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{int_of, text_of, Db, DbError};
use std::collections::BTreeSet;

const UNREADABLE: i64 = -1;
pub(super) type Link = (String, String, String);

impl Database {
    pub(super) fn links_of(&self, store: &dyn RowStore, scope: &str, owner: &str, key: Option<&str>) -> Result<Vec<Link>, DbError> {
        let mut pairs = vec![("scope", scope), ("owner", owner)];
        pairs.extend(key.map(|k| ("key", k)));
        let found = store.query("input_links", Some(&all_eq("input_links", &pairs)), &[], None, None).map_err(Db::kit)?;
        Ok(found.iter().map(|l| (text_of(l, "owner"), text_of(l, "key"), text_of(l, "digest"))).collect())
    }

    pub(super) fn holders(&self, store: &dyn RowStore, kind: &str, name: &str, hash: Option<&str>)
        -> Result<BTreeSet<(String, String, String)>, DbError> {
        let mut out = BTreeSet::new();
        let digests = indexed_digests(store, kind, name, hash)?;
        let digests: Vec<&str> = digests.iter().map(String::as_str).collect();
        for chunk in digests.chunks(CHUNK) {
            let which = among("input_links", "digest", chunk);
            for link in store.query_projected("input_links", &["scope", "owner", "key"], Some(&which), &[], None, None).map_err(Db::kit)? {
                out.insert((text_of(&link, "scope"), text_of(&link, "owner"), text_of(&link, "key")));
            }
        }
        Ok(out)
    }
}

fn indexed_digests(store: &dyn RowStore, kind: &str, name: &str, hash: Option<&str>)
    -> Result<BTreeSet<String>, DbError> {
    let mut pairs = vec![("kind", kind), ("name", name)];
    pairs.extend(hash.map(|h| ("hash", h)));
    let rows = store.query_projected("input_rows", &["position"], Some(&all_eq("input_rows", &pairs)), &[], None, None).map_err(Db::kit)?;
    let mut positions: Vec<i64> = rows.iter().map(|r| int_of(r, "position")).collect();
    positions.push(UNREADABLE);
    let mut digests = BTreeSet::new();
    for chunk in positions.chunks(CHUNK) {
        let which = among_ints("input_members", "position", chunk);
        for member in store.query_projected("input_members", &["digest"], Some(&which), &[], None, None).map_err(Db::kit)? {
            digests.insert(text_of(&member, "digest"));
        }
    }
    digests.extend(super::unreadable_sets::unreadable_sets(store)?);
    Ok(digests)
}
