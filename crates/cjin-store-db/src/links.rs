//! The input sets linked to tests, groups and inventories, read by owner or by the rows they hold, never all at once.
use super::inputs::{among, among_ints, rows_at, CHUNK};
use super::predicates::*;
use super::Database;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{int_of, text_of, Db, DbError};
use cjin_rows::{program_hash, Row};
use std::collections::BTreeSet;

/// One link: its owner (a test, a group's name, a source), its key and the digest of its set.
pub(super) type Link = (String, String, String);

impl Database {
    /// The links of `scope` whose owner (and key, when given) match.
    pub(super) fn links_of(&self, store: &dyn RowStore, scope: &str, owner: &str, key: Option<&str>) -> Result<Vec<Link>, DbError> {
        if self.1 < super::INDEXED {
            return Ok(Vec::new());
        }
        let mut pairs = vec![("scope", scope), ("owner", owner)];
        pairs.extend(key.map(|k| ("key", k)));
        let found = store.query("input_links", Some(&all_eq("input_links", &pairs)), &[], None, None).map_err(Db::kit)?;
        Ok(found.iter().map(|l| (text_of(l, "owner"), text_of(l, "key"), text_of(l, "digest"))).collect())
    }

    /// The rows of the set `digest`. Err when the set is missing, its members do not hash to its digest, or a member
    /// is not in the dictionary.
    pub(super) fn set_rows(&self, store: &dyn RowStore, digest: &str) -> Result<Vec<Row>, DbError> {
        let sets = store.query("input_sets", Some(&eq("input_sets", "digest", digest)), &[], Some(1), None).map_err(Db::kit)?;
        let Some(set) = sets.first() else { return Err(DbError::Backend(format!("missing input set {digest}"))) };
        let data = text_of(set, "members");
        let positions: Vec<usize> = serde_json::from_str(&data).map_err(|e| DbError::Backend(e.to_string()))?;
        if program_hash(data.as_bytes()) != digest {
            return Err(DbError::Backend(format!("invalid input set {digest}")));
        }
        rows_at(store, &positions)
    }

    /// The (scope, owner, key) of every link whose set holds a row of `kind` and `name` (at `hash` when given), found
    /// through the dictionary's index and the sets' member index.
    pub(super) fn holders(&self, store: &dyn RowStore, kind: &str, name: &str, hash: Option<&str>)
        -> Result<BTreeSet<(String, String, String)>, DbError> {
        let mut out = BTreeSet::new();
        if self.1 < super::INDEXED {
            return Ok(out);
        }
        let mut pairs = vec![("kind", kind), ("name", name)];
        pairs.extend(hash.map(|h| ("hash", h)));
        let rows = store.query("input_rows", Some(&all_eq("input_rows", &pairs)), &[], None, None).map_err(Db::kit)?;
        let positions: Vec<i64> = rows.iter().map(|r| int_of(r, "position")).collect();
        let mut digests = BTreeSet::new();
        for chunk in positions.chunks(CHUNK) {
            for member in store.query("input_members", Some(&among_ints("input_members", "position", chunk)), &[], None, None).map_err(Db::kit)? {
                digests.insert(text_of(&member, "digest"));
            }
        }
        let digests: Vec<&str> = digests.iter().map(String::as_str).collect();
        for chunk in digests.chunks(CHUNK) {
            for link in store.query("input_links", Some(&among("input_links", "digest", chunk)), &[], None, None).map_err(Db::kit)? {
                out.insert((text_of(&link, "scope"), text_of(&link, "owner"), text_of(&link, "key")));
            }
        }
        Ok(out)
    }
}
