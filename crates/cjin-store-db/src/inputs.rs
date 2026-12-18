//! Each distinct input has one position in an append-only dictionary (`input_rows`, indexed by kind, name and hash).
//! A set is the digest of its sorted positions, independent of test and runner; `input_members` indexes each set by
//! the positions it holds, so the owners of a row are found without reading any other set.
use super::predicates::*;
use super::Database;
use ccsrv_db::persistence_kit::{RowStore, StoragePredicate, TypedValue, Column};
use ccsrv_db::{int_of, text_of, Db, DbError};
use cjin_rows::{program_hash, Row};
use std::collections::{BTreeSet, HashMap, HashSet};

/// The most values one `IN` list carries.
pub(super) const CHUNK: usize = 400;

/// `table.column IN values`, for text values.
pub(super) fn among(table: &str, column: &str, texts: &[&str]) -> StoragePredicate {
    StoragePredicate::In(Column::new(table, column), texts.iter().map(|t| TypedValue::Text(t.to_string())).collect())
}

/// `table.column IN values`, for integer values.
pub(super) fn among_ints(table: &str, column: &str, ints: &[i64]) -> StoragePredicate {
    StoragePredicate::In(Column::new(table, column), ints.iter().map(|i| TypedValue::Int(*i)).collect())
}

/// The positions of those of `rows` already in the dictionary, read by their names.
pub(super) fn positions_of(store: &dyn RowStore, rows: &[&Row]) -> Result<HashMap<Row, usize>, DbError> {
    let wanted: HashSet<&Row> = rows.iter().copied().collect();
    let names: BTreeSet<&str> = rows.iter().map(|r| r.name.as_str()).collect();
    let names: Vec<&str> = names.into_iter().collect();
    let mut found = HashMap::new();
    for chunk in names.chunks(CHUNK) {
        for row in store.query("input_rows", Some(&among("input_rows", "name", chunk)), &[], None, None).map_err(Db::kit)? {
            let input = Row::new(&text_of(&row, "kind"), text_of(&row, "name"), text_of(&row, "hash"));
            if wanted.contains(&input) {
                found.insert(input, int_of(&row, "position") as usize);
            }
        }
    }
    Ok(found)
}

/// The rows at `positions`, in the order given. Err when one is not in the dictionary.
pub(super) fn rows_at(store: &dyn RowStore, positions: &[usize]) -> Result<Vec<Row>, DbError> {
    let distinct: BTreeSet<i64> = positions.iter().map(|&p| p as i64).collect();
    let distinct: Vec<i64> = distinct.into_iter().collect();
    let mut by_position = HashMap::new();
    for chunk in distinct.chunks(CHUNK) {
        for row in store.query("input_rows", Some(&among_ints("input_rows", "position", chunk)), &[], None, None).map_err(Db::kit)? {
            let input = Row::new(&text_of(&row, "kind"), text_of(&row, "name"), text_of(&row, "hash"));
            by_position.insert(int_of(&row, "position") as usize, input);
        }
    }
    positions.iter().map(|p| by_position.get(p).cloned().ok_or_else(|| DbError::Backend(format!("missing input row {p}")))).collect()
}

/// Prepare the data and all strings before taking SQLite's writer lock.
pub(super) struct Inputs {
    start: usize,
    positions: HashMap<Row, usize>,
    added: Vec<Row>,
    sets: HashMap<String, Vec<usize>>,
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
                    let id = self.start + self.added.len();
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
        self.sets.entry(digest.clone()).or_insert(members);
        self.links.push(values(&[("scope", scope), ("owner", owner), ("key", key), ("digest", &digest)], &[]));
        Ok(())
    }
}

impl Database {
    /// Publishes the links `prepare` makes, and what `save` writes, in one transaction. The positions of the rows
    /// already stored are read by their names; a concurrent writer that added rows first makes this one prepare again.
    /// No test runs under a transaction and a failed publication leaves no partial links.
    pub(super) fn publish<T>(
        &self,
        rows_of: impl Fn() -> Vec<Row>,
        prepare: impl Fn(&mut Inputs) -> Result<T, String>,
        save: impl Fn(&dyn RowStore, T) -> Result<(), DbError>,
    ) -> Result<(), String> {
        if self.1 < super::INDEXED {
            return Err("cannot publish to a legacy reader".into());
        }
        let wanted = rows_of();
        let wanted: Vec<&Row> = wanted.iter().collect();
        loop {
            let (start, positions) = self.read("publish", |store| {
                Ok((store.count("input_rows", None).map_err(Db::kit)?, positions_of(store, &wanted)?))
            }).map_err(|e| e.to_string())?;
            let mut inputs = Inputs { start, positions, added: vec![], sets: HashMap::new(), links: vec![], groups: HashSet::new() };
            let prepared = prepare(&mut inputs)?;
            let Inputs { added, sets, links, .. } = inputs;
            let committed = self.write("publish", |store| {
                if !added.is_empty() && store.count("input_rows", None).map_err(Db::kit)? != start {
                    return Ok(false);
                }
                for (offset, row) in added.iter().enumerate() {
                    let position = (start + offset) as i64;
                    let text = [("kind", row.kind.as_str()), ("name", row.name.as_str()), ("hash", row.hash.as_str())];
                    store.insert("input_rows", values(&text, &[("position", position)])).map_err(Db::kit)?;
                }
                for (digest, members) in &sets {
                    if store.count("input_sets", Some(&eq("input_sets", "digest", digest))).map_err(Db::kit)? != 0 {
                        continue;
                    }
                    let data = serde_json::to_string(members).map_err(|e| DbError::Backend(e.to_string()))?;
                    store.insert("input_sets", values(&[("digest", digest), ("members", &data)], &[])).map_err(Db::kit)?;
                    for &position in members {
                        store.insert("input_members", values(&[("digest", digest)], &[("position", position as i64)])).map_err(Db::kit)?;
                    }
                }
                for link in &links {
                    store.upsert("input_links", link.clone(), &keys(&["scope", "owner", "key"])).map_err(Db::kit)?;
                }
                save(store, prepared)?;
                Ok(true)
            }).map_err(|e| e.to_string())?;
            if committed {
                return Ok(());
            }
        }
    }
}
