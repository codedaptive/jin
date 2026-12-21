use super::prune_step::Walk;
use super::store_bytes::store_bytes;
use super::Database;
use cjin_store::{Prune, Pruned};

impl Database {
    pub(super) fn prune_all_inner(&self, request: &Prune) -> Result<Pruned, String> {
        self.marked()?;
        let Some(live) = &request.live else {
            return Err("prune_all: git did not name the live folders and branches; nothing removed".into());
        };
        let bytes_before = store_bytes(&self.0.path);
        super::settle_pass::settle_pass(&self.0, None).map_err(|e| self.failure("prune_all", e))?;
        self.4.store(true, std::sync::atomic::Ordering::Release);
        let mut walk = Walk::new(live);
        let mut cursor = Vec::new();
        loop {
            self.marked()?;
            let next = self.0.write(|store| {
                walk.prepare(store, request)?;
                walk.advance(store, &cursor)
            }).map_err(|e| self.failure("prune_all", e))?;
            let Some(next) = next else { break };
            cursor = next;
        }
        Ok(Pruned {
            results: walk.tally.results,
            receipts: walk.tally.receipts,
            outputs: walk.tally.outputs,
            bytes_before,
            vacuumed: self.0.vacuum().is_ok(),
            bytes_after: store_bytes(&self.0.path),
        })
    }
}
