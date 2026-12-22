use super::inputs::{among_ints, CHUNK};
use super::predicates::eq;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{int_of, text_of, Db, DbError};
use super::legacy_len::LegacyLen;
use super::members_of::members_of;
use cjin_rows::Row;
use cjin_store::SharedRows;
use std::collections::{BTreeSet, HashMap};

#[derive(Default)]
pub(super) struct SetCache {
    sets: HashMap<String, Option<SharedRows>>,
    rows: HashMap<usize, Row>,
    legacy: Option<LegacyLen>,
}

impl SetCache {
    pub(super) fn new(indexed: bool) -> Self {
        Self { legacy: (!indexed).then_some(LegacyLen::default()), ..Self::default() }
    }

    pub(super) fn rows(&mut self, store: &dyn RowStore, digest: &str) -> Result<Option<SharedRows>, DbError> {
        if let Some(rows) = self.sets.get(digest) {
            return Ok(rows.clone());
        }
        let rows = self.load(store, digest)?;
        self.sets.insert(digest.to_string(), rows.clone());
        Ok(rows)
    }

    fn load(&mut self, store: &dyn RowStore, digest: &str) -> Result<Option<SharedRows>, DbError> {
        let found = store.query_projected("input_sets", &["members"], Some(&eq("input_sets", "digest", digest)), &[], Some(1), None)
            .map_err(Db::kit)?;
        let Some(set) = found.first() else { return Ok(None) };
        let Some(positions) = members_of(digest, &text_of(set, "members")) else { return Ok(None) };
        let members: Option<Vec<Row>> = if let Some(legacy) = &mut self.legacy {
            let rows = legacy.rows(store)?;
            positions.iter().map(|&p| rows.get(p).cloned()).collect()
        } else {
            self.learn(store, &positions)?;
            positions.iter().map(|p| self.rows.get(p).cloned()).collect()
        };
        Ok(members.map(SharedRows::from))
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
