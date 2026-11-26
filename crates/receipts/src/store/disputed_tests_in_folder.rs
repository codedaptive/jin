use crate::{disputed_tests, read_test_list, Dispute};

use super::Store;

impl Store {
    /// The tests `dispute` is about (`disputed_tests`) in this working folder: each proven receipt's names from its
    /// test list in the shared directory under the store's root (`read_test_list`, the hashed folder else the legacy
    /// one), and, for a receipt that skipped tests, its skipped names from its full receipt (`full_receipt`: the
    /// directory or the store). A list or skipped names that cannot be read passes nothing. Its commit twin is
    /// `disputed_tests_at_commit`.
    pub fn disputed_tests_in_folder(&self, dispute: &Dispute) -> Vec<String> {
        disputed_tests(
            dispute,
            |r| read_test_list(&self.root, &r.check.id, &r.tests.list),
            |r| self.full_receipt(&r.id).map(|full| full.skipped_tests),
        )
    }
}
