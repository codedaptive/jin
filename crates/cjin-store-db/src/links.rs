//! Resolve the input sets referenced by a selection of tests, groups or inventories.
use super::predicates::*;
use super::Database;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{text_of, Db, DbError};
use cjin_rows::{program_hash, Row};
use std::collections::{BTreeSet, HashMap};

type Owner = (String, String);

impl Database {
    /// Visit each referenced set once, regardless of how many owners share it.
    pub(super) fn visit(
        &self, store: &dyn RowStore, scope: &str, filter: &[(&str, &str)],
        mut visit: impl FnMut(Vec<Owner>, &[usize], &[Row]),
    ) -> Result<(), DbError> {
        let Some(cache) = &self.1 else { return Ok(()) };
        let mut pairs = vec![("scope", scope)];
        pairs.extend_from_slice(filter);
        let mut owners = HashMap::<String, Vec<Owner>>::new();
        let which = all_eq("input_links", &pairs);
        for link in store.query("input_links", Some(&which), &[], None, None).map_err(Db::kit)? {
            let owner = (text_of(&link, "owner"), text_of(&link, "key"));
            owners.entry(text_of(&link, "digest")).or_default().push(owner);
        }
        if owners.is_empty() { return Ok(()); }
        let rows = cache.lock().unwrap().load(store)?;
        let requested = (!filter.is_empty() || owners.len() < 8).then(|| owners.keys().cloned().collect::<Vec<_>>());
        let mut consume = |set: &ccsrv_db::persistence_kit::StorageRow| -> Result<(), DbError> {
            let digest = text_of(set, "digest");
            let Some(links) = owners.remove(&digest) else { return Ok(()) };
            let data = text_of(set, "members");
            let ids: Vec<usize> = serde_json::from_str(&data).map_err(|e| DbError::Backend(e.to_string()))?;
            if program_hash(data.as_bytes()) != digest || ids.iter().any(|&i| i >= rows.len()) {
                return Err(DbError::Backend(format!("invalid input set {digest}")));
            }
            visit(links, &ids, &rows);
            Ok(())
        };
        if let Some(digests) = requested {
            for digest in digests {
                let which = eq("input_sets", "digest", &digest);
                for set in store.query("input_sets", Some(&which), &[], None, None).map_err(Db::kit)? {
                    consume(&set)?;
                }
            }
        } else {
            for set in store.query("input_sets", None, &[], None, None).map_err(Db::kit)? {
                consume(&set)?;
            }
        }
        match owners.keys().next() {
            Some(digest) => Err(DbError::Backend(format!("missing input set {digest}"))),
            None => Ok(()),
        }
    }

    /// Memoize by dictionary position so overlapping sets evaluate each input at most once.
    pub(super) fn select_inputs(
        &self, store: &dyn RowStore, mut select: impl FnMut(&Row) -> bool,
    ) -> Result<BTreeSet<Owner>, DbError> {
        let mut selected = BTreeSet::new();
        let mut seen = Vec::new();
        self.visit(store, "test", &[], |owners, ids, rows| {
            seen.resize(rows.len(), None);
            let mut matched = false;
            for &i in ids {
                matched |= *seen[i].get_or_insert_with(|| select(&rows[i]));
            }
            if matched { selected.extend(owners); }
        })?;
        Ok(selected)
    }
}
