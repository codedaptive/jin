//! latest_here: the receipt a run on one platform takes its earlier test list and `--failed`'s tests from.
use super::latest_receipt;
use receipts::{Receipt, StoredReceipt, Verdict};

/// The latest whole-run receipt of `definition` (as `latest_receipt` chooses it) among the `candidates` made on
/// `platform`, any build or tool versions, every `not available` one passed over (spec s7, s13); `None` when there is
/// none.
pub fn latest_here(candidates: &[StoredReceipt], definition: &str, platform: &str) -> Option<Receipt> {
    latest_receipt(
        &candidates
            .iter()
            .filter(|stored| stored.receipt.platform == platform)
            .filter(|stored| stored.receipt.outcome.verdict != Verdict::NotAvailable)
            .cloned()
            .collect::<Vec<_>>(),
        definition,
    )
    .map(|stored| stored.receipt.clone())
}
