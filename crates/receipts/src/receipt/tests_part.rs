use serde::{Deserialize, Serialize};

use super::FailingTest;

/// What the tests did: counts, failures, the list of names by hash and the names that went missing. The skipped
/// names and `not_counted` are `FullReceipt`'s: its text puts them in `tests` as `skipped_names` and `not_counted`.
/// A full receipt that is not counted (`FullReceipt::not_counted`) holds zeros here once it is sealed or read back,
/// and no answer may show them as a count.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TestsPart {
    pub passed: u64,
    pub failed: u64,
    pub skipped: u64,
    pub failures: Vec<FailingTest>,
    /// `test_list_hash` of the names that ran; the list file is `tests-<list>.txt`.
    pub list: String,
    /// The earlier list this run was compared with; `None` when there was none to compare with.
    pub earlier_list: Option<String>,
    /// Names in the earlier list that did not run in this one.
    pub missing: Vec<String>,
}
