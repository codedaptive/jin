use super::{listing_ended::listing_ended, rank_change, Execution};
use cjin_rows::Row;
use cjin_runner::{Discovery, ListingError};
use std::time::{Instant, SystemTime};

impl Execution<'_> {
    pub fn changed_first(
        &self, started: SystemTime, since: Instant, root: &str, rows: &[Row], tests: &[String],
        error: ListingError, evidence: Option<&cjin_rows::RunEvidence>,
    ) -> ListingError {
        if listing_ended(&error) {
            return error;
        }
        let mut rows = rows.to_vec();
        rows.extend(self.evaluator.list_rows(root));
        let Err(unkept) = self.kept_listing(started, since, root, Discovery {
            rows,
            tests: tests.to_vec(),
            ignored: vec![],
            uncollected: vec![],
            roles: Default::default(),
            evidence: Default::default(),
        }, evidence) else { return error };
        rank_change(since, error, unkept)
    }
}

#[cfg(test)]
#[path = "changed_first_tests.rs"]
mod tests;
