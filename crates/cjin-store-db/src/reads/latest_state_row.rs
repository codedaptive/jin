use super::lookup_receipt::lookup_receipt;
use crate::Database;
use ccsrv_db::persistence_kit::StorageRow;
use std::time::Instant;

impl Database {
    pub(super) fn latest_state_row(&self, call: &str, node: &str, level: &str) -> Result<Option<StorageRow>, String> {
        self.check(call, Instant::now())?;
        let mut unread = vec![];
        let found = self.read(call, |store| {
            lookup_receipt(store, "receipt_states", &[("node", node), ("level", level)], &mut unread)
        });
        self.meet(unread);
        found.map_err(|e| self.failure(call, e))
    }
}
