use super::Cargo;
use cjin_execution::{own_write_unchanged, read_written};
use cjin_rows::{WatchedChanges, WT};
use std::time::SystemTime;

impl Cargo<'_> {
    pub(super) fn listing_events(&self) -> impl Fn(SystemTime) -> WatchedChanges + Sync + '_ {
        let events = self.ctx.events;
        let evaluator = self.ctx.evaluator;
        let own_locks = &self.own_locks;
        move |started| {
            let mut changes = events.map(|watch| watch(started)).unwrap_or_default();
            if changes.named.is_empty() {
                return changes;
            }
            let locks = own_locks.lock().unwrap_or_else(|e| e.into_inner()).clone();
            changes.named.retain(|name| {
                let Some(record) = locks.get(name) else { return true };
                own_write_unchanged(record, read_written(&evaluator.top().join(name)), &evaluator.now(WT, name).hash).is_none()
            });
            changes
        }
    }
}
