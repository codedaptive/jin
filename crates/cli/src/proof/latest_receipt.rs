//! latest_receipt: the newest whole-run receipt of a check's definition, whatever code it ran on.
use receipts::{RunScope, StoredReceipt};

/// Among the receipts of a whole run (scope `Whole` or `NoCheckFile`) whose definition hash is `definition`, the
/// one that started last, ties going to the larger id; `None` when there is none.
pub fn latest_receipt<'a>(candidates: &'a [StoredReceipt], definition: &str) -> Option<&'a StoredReceipt> {
    candidates
        .iter()
        .filter(|stored| matches!(stored.scope, RunScope::Whole | RunScope::NoCheckFile))
        .filter(|stored| stored.receipt.check.definition_hash == definition)
        .max_by(|a, b| {
            (a.receipt.time.started_ms, &a.receipt.id).cmp(&(b.receipt.time.started_ms, &b.receipt.id))
        })
}
