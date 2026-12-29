use crate::support::predicates::all_eq;
use super::standing::standing;
use crate::Database;
use ccsrv_db::persistence_kit::{Column, OrderClause, StorageRow};
use ccsrv_db::Db;
use std::time::Instant;

impl Database {
    pub(super) fn latest_state_row(&self, call: &str, node: &str, level: &str) -> Result<Option<StorageRow>, String> {
        self.check(call, Instant::now())?;
        let order = [OrderClause::descending(Column::new("receipt_states", "sequence"))];
        let which = all_eq("receipt_states", &[("node", node), ("level", level)]);
        let mut unread = vec![];
        let rows = self.read(call, |store| {
            let which = standing(store, "receipt_states", "id", which, &mut unread)?;
            store.query("receipt_states", Some(&which), &order, Some(1), None).map_err(Db::kit)
        });
        self.meet(unread);
        rows.map(|rows| rows.into_iter().next()).map_err(|e| self.failure(call, e))
    }
}
