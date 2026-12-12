use crate::{disputed_tests, read_test_list, Dispute};

use super::Store;

impl Store {
    pub fn disputed_tests_in_folder(&self, dispute: &Dispute) -> Vec<String> {
        disputed_tests(
            dispute,
            |r| read_test_list(&self.root, &r.check.id, &r.tests.list).or_else(|| self.test_names(&r.id)),
            |r| self.full_receipt(&r.id).map(|full| full.skipped_tests),
        )
    }
}
