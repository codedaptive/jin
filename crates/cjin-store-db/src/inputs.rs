//! Each distinct input has one position in an append-only dictionary.
//! A set is the digest of its sorted positions, independent of test and runner.
use super::predicates::*;
use super::{decode_rows, encode_rows, Database};
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{int_of, text_of, Db, DbError};
use cjin_rows::{program_hash, Row};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

#[derive(Default)]
pub(super) struct Dictionary {
    blocks: usize,
    rows: Arc<Vec<Row>>,
}

impl Dictionary {
    /// Readers may see another writer's new links. Load the dictionary after the links.
    pub fn load(&mut self, store: &dyn RowStore) -> Result<Arc<Vec<Row>>, DbError> {
        if self.blocks != store.count("input_blocks", None).map_err(Db::kit)? {
            let mut blocks = store.query("input_blocks", None, &[], None, None).map_err(Db::kit)?;
            blocks.sort_unstable_by_key(|b| int_of(b, "id"));
            let mut rows = Vec::new();
            for (index, block) in blocks.iter().enumerate() {
                if int_of(block, "id") != index as i64 {
                    return Err(DbError::Backend("missing input block".into()));
                }
                rows.extend(decode_rows(&text_of(block, "data")).map_err(DbError::Backend)?);
            }
            self.blocks = blocks.len();
            self.rows = Arc::new(rows);
        }
        Ok(self.rows.clone())
    }
}

/// Prepare the data and all strings before taking SQLite's writer lock.
pub(super) struct Inputs {
    positions: HashMap<Row, usize>,
    added: Vec<Row>,
    sets: HashMap<String, Values>,
    links: Vec<Values>,
    groups: HashSet<(String, String)>,
}

impl Inputs {
    /// Link one owner to a set. Cargo supplies the same group once per test.
    pub fn link(&mut self, scope: &str, owner: &str, key: &str, rows: &[Row]) -> Result<(), String> {
        if scope == "group" && !self.groups.insert((owner.into(), key.into())) {
            return Ok(());
        }
        let mut members = Vec::with_capacity(rows.len());
        for row in rows {
            let id = match self.positions.get(row) {
                Some(&id) => id,
                None => {
                    let id = self.positions.len();
                    self.positions.insert(row.clone(), id);
                    self.added.push(row.clone());
                    id
                }
            };
            members.push(id);
        }
        members.sort_unstable();
        members.dedup();
        let data = serde_json::to_string(&members).map_err(|e| e.to_string())?;
        let digest = program_hash(data.as_bytes());
        self.sets.entry(digest.clone()).or_insert_with(|| values(&[("digest", &digest), ("members", &data)], &[]));
        self.links.push(values(&[("scope", scope), ("owner", owner), ("key", key), ("digest", &digest)], &[]));
        Ok(())
    }
}

impl Database {
    /// If a concurrent writer assigned positions first, rebuild against its dictionary.
    /// No test runs under a transaction and a failed publication leaves no partial links.
    pub(super) fn publish<T>(
        &self,
        prepare: impl Fn(&mut Inputs) -> Result<T, String>,
        save: impl Fn(&dyn RowStore, T) -> Result<(), DbError>,
    ) -> Result<(), String> {
        loop {
            let mut dictionary = self.1.as_ref().ok_or("cannot publish to a legacy reader")?.lock().unwrap();
            let rows = self.0.read(|s| dictionary.load(s)).map_err(|e| e.to_string())?;
            let start = dictionary.blocks;
            drop(dictionary);
            let positions = rows.iter().enumerate().map(|(i, r)| (r.clone(), i)).collect();
            let mut inputs = Inputs {
                positions, added: vec![], sets: HashMap::new(), links: vec![], groups: HashSet::new(),
            };
            let prepared = prepare(&mut inputs)?;
            let mut blocks = Vec::new();
            for (i, rows) in inputs.added.chunks(512).enumerate() {
                blocks.push(values(&[("data", &encode_rows(rows)?)], &[("id", (start + i) as i64)]));
            }
            let Inputs { sets, links, .. } = inputs;
            let set_key = keys(&["digest"]);
            let link_key = keys(&["scope", "owner", "key"]);
            let committed = self.0.write(|store| {
                if !blocks.is_empty() && store.count("input_blocks", None).map_err(Db::kit)? != start {
                    return Ok(false);
                }
                for block in blocks {
                    store.insert("input_blocks", block).map_err(Db::kit)?;
                }
                for set in sets.into_values() {
                    store.upsert("input_sets", set, &set_key).map_err(Db::kit)?;
                }
                for link in links {
                    store.upsert("input_links", link, &link_key).map_err(Db::kit)?;
                }
                save(store, prepared)?;
                Ok(true)
            }).map_err(|e| e.to_string())?;
            if committed { return Ok(()); }
        }
    }
}
