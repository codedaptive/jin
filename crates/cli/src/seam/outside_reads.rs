//! OutsideReads: one `ccjin run`'s reads of the outside inputs its checks declare (spec s8:278).
//! No sibling test: it only declares a plain struct; its methods' files (`outside_reads_kept`, `outside_reads_fresh`)
//! have the tests.
use receipts::OutsideState;
use std::collections::BTreeMap;

/// The state read for each outside input, keyed by the entry exactly as a check declares it. A kept read serves only
/// checks answered from receipts; every one is dropped the moment any check's command is about to start, since that
/// command may change what it read.
#[derive(Debug, Default)]
pub(crate) struct OutsideReads {
    pub(super) kept: BTreeMap<String, OutsideState>,
}
