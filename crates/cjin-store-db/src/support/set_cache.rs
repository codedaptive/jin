use super::among_ints::among_ints;
use super::chunk::CHUNK;
use super::input_owners::InputOwners;
use super::input_row::input_row;
use super::set_members::set_members;
use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::{unread_input, Unmet};
use crate::Database;
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore, StorageRow, TypedValue::Text};
use ccsrv_db::{Db, DbError};
use cjin_rows::Row;
use cjin_store::SharedRows;
use std::collections::{BTreeSet, HashMap};

#[derive(Default)]
pub(crate) struct SetCache {
    sets: HashMap<String, Option<SharedRows>>,
    rows: HashMap<usize, Option<Row>>,
    owners: InputOwners,
}

impl SetCache {
    pub(super) fn rows(&mut self, db: &Database, store: &dyn RowStore, digest: &str) -> Result<Option<SharedRows>, DbError> {
        if let Some(rows) = self.sets.get(digest) {
            return Ok(rows.clone());
        }
        let mut unread = Vec::new();
        let rows = self.load(store, digest, None, &mut unread);
        if !unread.is_empty() { db.meet(unread); }
        let rows = rows?;
        self.sets.insert(digest.to_string(), rows.clone());
        Ok(rows)
    }

    pub(crate) fn load(
        &mut self, store: &dyn RowStore, digest: &str, swept: Option<&str>, unread: &mut Vec<Unmet>,
    ) -> Result<Option<SharedRows>, DbError> {
        let swept = swept.map(|name| if name == "?" { InputOwners::FALLBACK } else { name });
        if let Some(positions) = set_members(store, digest)? {
            self.learn(store, &positions, swept, unread)?;
            if swept.is_none() || positions.iter().all(|p| self.rows.contains_key(p)) {
                let members: Option<Vec<Row>> = positions.iter().map(|p| self.rows.get(p)?.clone()).collect();
                return Ok(members.map(SharedRows::from));
            }
        }
        if let Some(name) = swept {
            unread.push(unread_input("input_sets", vec![Some(Text(digest.into()))], name, "its members cannot be read"));
        }
        Ok(None)
    }

    fn learn(
        &mut self, store: &dyn RowStore, positions: &[usize], swept: Option<&str>, unread: &mut Vec<Unmet>,
    ) -> Result<(), DbError> {
        let unknown: BTreeSet<_> = positions.iter().filter(|p| !self.rows.contains_key(p))
            .filter_map(|&p| i64::try_from(p).ok()).collect();
        let order = [OrderClause::ascending(Column::new("input_rows", "position"))];
        for chunk in unknown.into_iter().collect::<Vec<_>>().chunks(CHUNK) {
            let which = among_ints("input_rows", "position", chunk);
            for row in store.query("input_rows", Some(&which), &order, None, None).map_err(Db::kit)? {
                match input_row(&row) {
                    Ok((input, position)) => { self.rows.insert(position, Some(input)); }
                    Err(reason) => unread.push(self.damaged(store, &row, swept, &reason)?),
                }
            }
        }
        Ok(())
    }

    fn damaged(
        &mut self, store: &dyn RowStore, row: &StorageRow, swept: Option<&str>, reason: &str,
    ) -> Result<Unmet, DbError> {
        let position = row.int_in("position", "position").ok().and_then(|p| usize::try_from(p).ok());
        let name = if let Some(position) = position {
            self.rows.insert(position, None);
            self.owners.for_position(store, position, swept)?
        } else {
            InputOwners::FALLBACK
        };
        let identity = ["position", "kind", "name", "hash"].map(|column| row.get(column).cloned());
        Ok(unread_input("input_rows", identity.into(), name, reason))
    }
}

#[cfg(test)]
#[path = "set_cache_tests.rs"]
mod tests;
