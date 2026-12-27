use super::store_bytes::store_bytes;
use super::vacuum_outcome::vacuum_outcome;
use super::walk::Walk;
use super::Database;
use cjin_store::{Prune, Pruned};

impl Database {
    pub(super) fn prune_all_inner(&self, request: &Prune) -> Result<Pruned, String> {
        self.refuse_read_only("prune_all")?;
        let Some(live) = &request.live else {
            return Err("prune_all: git did not name the live folders and branches; nothing removed".into());
        };
        self.marked()?;
        let _lock = self.prune_lock()?;
        let bytes_before = store_bytes(&self.0.path);
        let started = self.call_state().start().map(|s| s.started_ms);
        let mut walk = Walk::new(live, started, self.8.clone());
        let pruned = self.write_unbounded("prune_all", Self::marked, |store| {
            walk.prepare(store, request)?;
            let mut cursor = Vec::new();
            while let Some(next) = walk.advance(store, &cursor)? {
                cursor = next;
            }
            Ok(())
        });
        self.meet(walk.unread);
        pruned.map_err(|e| self.failure("prune_all", e))?;
        let (vacuumed, vacuum_error) = vacuum_outcome(self.0.vacuum());
        Ok(Pruned {
            results: walk.tally.results,
            receipts: walk.tally.receipts,
            outputs: walk.tally.outputs,
            bytes_before,
            vacuumed,
            vacuum_error,
            bytes_after: store_bytes(&self.0.path),
        })
    }
}
