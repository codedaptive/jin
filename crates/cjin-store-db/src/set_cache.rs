use super::inputs::{among_ints, CHUNK};
use super::predicates::eq;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{int_of, text_of, Db, DbError};
use cjin_rows::{program_hash, Row};
use std::collections::{BTreeSet, HashMap};

#[derive(Default)]
pub(super) struct SetCache {
    sets: HashMap<String, Vec<Row>>,
    rows: HashMap<usize, Row>,
}

impl SetCache {
    pub(super) fn rows(&mut self, store: &dyn RowStore, digest: &str) -> Result<Vec<Row>, DbError> {
        if let Some(rows) = self.sets.get(digest) {
            return Ok(rows.clone());
        }
        let found = store.query_projected("input_sets", &["members"], Some(&eq("input_sets", "digest", digest)), &[], Some(1), None)
            .map_err(Db::kit)?;
        let Some(set) = found.first() else { return Err(DbError::Backend(format!("missing input set {digest}"))) };
        let data = text_of(set, "members");
        if program_hash(data.as_bytes()) != digest {
            return Err(DbError::Backend(format!("invalid input set {digest}")));
        }
        let positions: Vec<usize> = serde_json::from_str(&data).map_err(|e| DbError::Backend(e.to_string()))?;
        self.learn(store, &positions)?;
        let rows = positions.iter()
            .map(|p| self.rows.get(p).cloned().ok_or_else(|| DbError::Backend(format!("missing input row {p}"))))
            .collect::<Result<Vec<_>, _>>()?;
        self.sets.insert(digest.to_string(), rows.clone());
        Ok(rows)
    }

    fn learn(&mut self, store: &dyn RowStore, positions: &[usize]) -> Result<(), DbError> {
        let unknown: BTreeSet<i64> = positions.iter().filter(|p| !self.rows.contains_key(p)).map(|&p| p as i64).collect();
        let unknown: Vec<i64> = unknown.into_iter().collect();
        for chunk in unknown.chunks(CHUNK) {
            for row in store.query("input_rows", Some(&among_ints("input_rows", "position", chunk)), &[], None, None).map_err(Db::kit)? {
                let input = Row::new(&text_of(&row, "kind"), text_of(&row, "name"), text_of(&row, "hash"));
                self.rows.insert(int_of(&row, "position") as usize, input);
            }
        }
        Ok(())
    }
}
