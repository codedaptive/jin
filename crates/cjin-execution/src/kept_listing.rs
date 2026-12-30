use super::{changes::{lost_event, mark_failed}, named_by_events::named_by_events, settled_events::settled_events, Execution};
use cjin_runner::{Discovery, ListingError, Unkept};
use std::collections::BTreeSet;
use std::time::{Instant, SystemTime};

impl Execution<'_> {
    pub fn kept_listing(
        &self, started: SystemTime, since: Instant, root: &str, discovery: Discovery,
        evidence: Option<&cjin_rows::RunEvidence>,
    ) -> Result<Discovery, ListingError> {
        let mut changes = crate::legacy_reports::legacy_reports(self, started, since);
        let faults: Vec<_> = changes.as_ref().and_then(mark_failed).into_iter().collect();
        let late = changes.as_ref().is_some_and(|changes| changes.late);
        let seen = changes.as_mut().and_then(|changes| {
            if let Some(reason) = lost_event(changes) {
                return Some(reason);
            }
            settled_events(self, changes, &BTreeSet::new(), &mut BTreeSet::new(), started);
            discovery.rows.iter().find(|row| named_by_events(row, changes))
                .map(|row| Unkept::Changed(row.name.clone()))
        });
        let unkept = seen
            .or_else(|| self.evaluator.changed_since(&discovery.rows, started, evidence).map(Unkept::Changed))
            .or_else(|| late.then_some(Unkept::LateReports));
        let message = match (&unkept, faults.first()) {
            (Some(reason), _) => reason.message(cjin_rows::Ran::Listing { root, tests_left: &discovery.tests }),
            (None, Some(mark)) => mark.cause.clone(),
            (None, None) => return Ok(discovery),
        };
        Err(ListingError::Pending { message, tracer_reason: None, tests: discovery.tests, stop: None, faults, unkept })
    }
}

#[cfg(test)]
#[path = "kept_listing_tests.rs"]
mod tests;
