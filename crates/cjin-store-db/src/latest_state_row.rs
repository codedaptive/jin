use super::{predicates::all_eq, Database, RECEIPTS};
use ccsrv_db::persistence_kit::{Column, OrderClause, StorageRow};
use ccsrv_db::Db;
use std::time::Instant;

impl Database {
    pub(super) fn latest_state_row(&self, call: &str, node: &str, level: &str) -> Result<Option<StorageRow>, String> {
        self.check(call, Instant::now())?;
        if self.1 < RECEIPTS {
            return Ok(None);
        }
        let order = [OrderClause::descending(Column::new("receipt_states", "sequence"))];
        let which = all_eq("receipt_states", &[("node", node), ("level", level)]);
        self.read(call, |store| {
            store.query("receipt_states", Some(&which), &order, Some(1), None).map_err(Db::kit)
        }).map(|rows| rows.into_iter().next()).map_err(|e| self.failure(call, e))
    }
}
