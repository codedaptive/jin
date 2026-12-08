//! SealedRun: one run's sealed receipt and the parts publishing takes beside it, all but the staged log.
//! No sibling test: it only declares a plain struct, which has no behaviour a test could fail on.
use receipts::{RunScope, SealedReceipt};
use serde_json::Value;

/// What `receipt_from_run` makes of a run: the receipt scrubbed and sealed, the run's scrubbed test names, the kind of
/// run and its full results. The caller adds the `StagedLog` the receipt was sealed from to make the
/// `receipts::StagedRunOutput` the store publishes.
#[derive(Debug, Clone)]
pub struct SealedRun {
    pub sealed: SealedReceipt,
    pub test_names: Vec<String>,
    pub scope: RunScope,
    pub results: Value,
}
