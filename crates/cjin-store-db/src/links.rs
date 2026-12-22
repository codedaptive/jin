use super::inputs::{among, among_ints, CHUNK};
use super::legacy_len::LegacyLen;
use super::predicates::*;
use super::Database;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{int_of, text_of, Db, DbError};
use cjin_rows::Row;
use std::collections::BTreeSet;

pub(super) const LINKED: i32 = 2;
pub(super) type Link = (String, String, String);

impl Database {
    pub(super) fn links_of(&self, store: &dyn RowStore, scope: &str, owner: &str, key: Option<&str>) -> Result<Vec<Link>, DbError> {
        if self.1 < LINKED {
            return Ok(Vec::new());
        }
        let mut pairs = vec![("scope", scope), ("owner", owner)];
        pairs.extend(key.map(|k| ("key", k)));
        let found = store.query("input_links", Some(&all_eq("input_links", &pairs)), &[], None, None).map_err(Db::kit)?;
        Ok(found.iter().map(|l| (text_of(l, "owner"), text_of(l, "key"), text_of(l, "digest"))).collect())
    }

    pub(super) fn holders(&self, store: &dyn RowStore, kind: &str, name: &str, hash: Option<&str>, legacy: &mut LegacyLen)
        -> Result<BTreeSet<(String, String, String)>, DbError> {
        let mut out = BTreeSet::new();
        if self.1 < LINKED {
            return Ok(out);
        }
        let digests = if self.1 < super::INDEXED {
            legacy_digests(legacy.rows(store)?, store, kind, name, hash)?
        } else {
            let repaired = self.1 >= super::CALLS && super::repaired::repaired(store)?;
            indexed_digests(store, kind, name, hash, repaired)?
        };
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

fn legacy_digests(rows: &[Row], store: &dyn RowStore, kind: &str, name: &str, hash: Option<&str>)
    -> Result<BTreeSet<String>, DbError> {
    let positions: BTreeSet<usize> = rows.iter().enumerate()
        .filter(|(_, row)| row.kind == kind && row.name == name && hash.is_none_or(|h| row.hash == h))
        .map(|(i, _)| i).collect();
    let mut digests = BTreeSet::new();
    for set in store.query_projected("input_sets", &["digest", "members"], None, &[], None, None).map_err(Db::kit)? {
        let digest = text_of(&set, "digest");
        let held = match super::members_of::members_of(&digest, &text_of(&set, "members")) {
            Some(members) => members.iter().any(|position| *position >= rows.len() || positions.contains(position)),
            None => true,
        };
        if held {
            digests.insert(digest);
        }
    }
    Ok(digests)
}

fn indexed_digests(store: &dyn RowStore, kind: &str, name: &str, hash: Option<&str>, repaired: bool)
    -> Result<BTreeSet<String>, DbError> {
    let mut pairs = vec![("kind", kind), ("name", name)];
    pairs.extend(hash.map(|h| ("hash", h)));
    let rows = store.query_projected("input_rows", &["position"], Some(&all_eq("input_rows", &pairs)), &[], None, None).map_err(Db::kit)?;
    let mut positions: Vec<i64> = rows.iter().map(|r| int_of(r, "position")).collect();
    positions.push(super::upgrade::UNREADABLE);
    let mut digests = BTreeSet::new();
    for chunk in positions.chunks(CHUNK) {
        let which = among_ints("input_members", "position", chunk);
        for member in store.query_projected("input_members", &["digest"], Some(&which), &[], None, None).map_err(Db::kit)? {
            digests.insert(text_of(&member, "digest"));
        }
    }
    if !repaired {
        digests.extend(super::unreadable_sets::unreadable_sets(store)?);
    }
    Ok(digests)
}
