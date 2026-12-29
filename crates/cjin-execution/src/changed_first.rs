use super::{rank_change, Execution};
use cjin_rows::Row;
use cjin_runner::{Discovery, ListingError};
use std::time::{Instant, SystemTime};

impl Execution<'_> {
    pub fn changed_first(
        &self, started: SystemTime, since: Instant, root: &str, rows: &[Row], tests: &[String],
        error: ListingError,
    ) -> ListingError {
        if let ListingError::Pending { stop: Some(_), .. } = error {
            return error;
        }
        let mut rows = rows.to_vec();
        rows.extend(self.evaluator.list_rows(root));
        let Err(unkept) = self.kept_listing(started, root, Discovery {
            rows,
            tests: tests.to_vec(),
            ignored: vec![],
            uncollected: vec![],
            roles: Default::default(),
        }) else { return error };
        rank_change(since, error, unkept)
    }
}

#[cfg(test)]
#[path = "changed_first_tests.rs"]
mod tests;
