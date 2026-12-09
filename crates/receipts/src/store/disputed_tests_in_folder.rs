use crate::{disputed_tests, read_test_list, Dispute};

use super::Store;

impl Store {
    /// The tests `dispute` is about (`disputed_tests`) in this working folder: each passing receipt's (`proven` or
    /// `flaky`) names from its test list in the shared directory under the store's root (`read_test_list`: the first
    /// of the check's folders that holds it wins, hashed, else legacy: `check_folder_candidates`; a list there that is
    /// not UTF-8 gives nothing, and a file that cannot be read counts as not found), and, for a receipt that skipped
    /// tests, its skipped names from its full receipt (`full_receipt`: the directory or the store). A list in none of
    /// the folders, or skipped names that cannot be read, passes nothing. Its commit twin is `disputed_tests_at_commit`.
    pub fn disputed_tests_in_folder(&self, dispute: &Dispute) -> Vec<String> {
        disputed_tests(
            dispute,
            |r| read_test_list(&self.root, &r.check.id, &r.tests.list),
            |r| self.full_receipt(&r.id).map(|full| full.skipped_tests),
        )
    }
}
