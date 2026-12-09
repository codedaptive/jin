//! OutsideReads: one `ccjin run`'s reads of the outside inputs its checks declare (spec s8:278).
//! No sibling test: it only declares a plain struct and its reader's type; its methods' files (`outside_reads_kept`,
//! `outside_reads_fresh`) have the tests.
use receipts::OutsideState;
use std::collections::BTreeMap;

type Reader = fn(&checks::Check, &std::path::Path) -> Result<Vec<runners::OutsideState>, String>;

/// The state read for each outside input, keyed by the entry exactly as a check declares it. A kept read serves only
/// checks answered from receipts; every one is dropped when a check that runs reads its inputs fresh (before it takes
/// its locks, and again just before its command starts), since that command may change what it read.
#[derive(Debug, Default)]
pub(crate) struct OutsideReads {
    pub(super) kept: BTreeMap<String, OutsideState>,
    /// None reads with `runners::outside_state`; a test sets its own reader to see or change what each read finds.
    pub(super) read: Option<Reader>,
}
