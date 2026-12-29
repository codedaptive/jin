use crate::support::predicates::all_eq;
use super::newest_readable::newest_readable;
use super::standing::standing;
use crate::Database;
use ccsrv_db::persistence_kit::StorageRow;
use std::time::Instant;

impl Database {
    pub(super) fn latest_state_row(&self, call: &str, node: &str, level: &str) -> Result<Option<StorageRow>, String> {
        self.check(call, Instant::now())?;
        let which = all_eq("receipt_states", &[("node", node), ("level", level)]);
        let mut unread = vec![];
        let found = self.read(call, |store| {
            let which = standing(store, "receipt_states", "id", which, &mut unread)?;
            newest_readable(store, "receipt_states", Some(&which), &mut unread)
        });
        self.meet(unread);
        found.map_err(|e| self.failure(call, e))
    }
}
