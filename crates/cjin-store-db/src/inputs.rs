use super::predicates::{values, Values};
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

pub(super) struct Inputs {
    pub(super) start: usize,
    pub(super) positions: HashMap<Row, usize>,
    pub(super) added: Vec<Row>,
    pub(super) sets: HashMap<String, Vec<usize>>,
    pub(super) links: Vec<Values>,
    pub(super) groups: HashSet<(String, String)>,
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
