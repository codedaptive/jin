#[path = "legacy_listing.rs"]
mod legacy_listing;

use super::Cargo;
use cjin_execution::{read_written, Execution};
use cjin_rows::{WatchMode, WT};
use legacy_listing::LegacyListing;

impl Cargo<'_> {
    pub(super) fn with_listing_events<T>(&self, list: impl FnOnce(&Execution<'_>) -> T) -> T {
        let Some(watcher) = self.ctx.events.filter(|watcher| watcher.mode() == WatchMode::Legacy) else {
            return list(&self.ctx);
        };
        let evaluator = self.ctx.evaluator;
        let events = LegacyListing {
            watcher,
            locks: &self.own_locks,
            current: &|name| (read_written(&evaluator.top().join(name)), evaluator.now(WT, name).hash),
        };
        list(&Execution { events: Some(&events), ..self.ctx })
    }
}

#[cfg(test)]
#[path = "listing_events_tests.rs"]
mod tests;
