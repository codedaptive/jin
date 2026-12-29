use super::{changes::LOST, named_by_events::named_by_events, settled_events::settled_events, Execution};
use cjin_runner::{Discovery, ListingError};
use std::collections::BTreeSet;
use std::time::SystemTime;

impl Execution<'_> {
    pub fn kept_listing(
        &self, started: SystemTime, root: &str, discovery: Discovery,
    ) -> Result<Discovery, ListingError> {
        let changed = self.events.and_then(|events| {
            let mut changes = events(started);
            if changes.lost {
                return Some(LOST.to_owned());
            }
            settled_events(self, &mut changes, &BTreeSet::new(), &mut BTreeSet::new(), started);
            discovery.rows.iter().find(|row| named_by_events(row, &changes)).map(|row| row.name.clone())
        });
        let Some(file) = changed.or_else(|| self.evaluator.changed_since(&discovery.rows, started)) else {
            return Ok(discovery);
        };
        Err(ListingError::Pending {
            message: cjin_rows::changed_while(&file, cjin_rows::Ran::Listing { root, tests_left: &discovery.tests }),
            tracer_fault: false,
            tests: discovery.tests,
            stop: None,
            fault: None,
            changed: Some(file),
        })
    }
}

#[cfg(test)]
#[path = "kept_listing_tests.rs"]
mod tests;
